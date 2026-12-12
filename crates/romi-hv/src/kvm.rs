#![allow(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{c_char, c_int, c_ulong, c_void};
use std::io;
use std::mem::size_of;
use std::ptr;
use std::sync::{Arc, Mutex};

use crate::error::{HvError, HvResult};
use crate::memory::{validate_mapping, HostMemory, MemoryPermissions, MemoryRegion};
pub use crate::regs::check_sregs_kernel_rules;
use crate::regs::{DescriptorTable, SegmentReg, SpecialRegs, StandardRegs};
use crate::traits::{
    Hypervisor, InterruptInjector, InterruptMessage, IoDirection, Vcpu, VirtualMachine, VmConfig,
    VmExit,
};

const PAGE_SIZE: usize = 4096;
const KVM_API_VERSION: c_int = 12;
const KVM_CAP_USER_MEMORY: c_ulong = 3;
const KVM_CAP_EXT_CPUID: c_ulong = 7;
const KVM_CAP_SPLIT_IRQCHIP: u32 = 121;
const KVM_SPLIT_IRQCHIP_IOAPIC_ROUTES: u64 = 24;
const KVM_MEM_READONLY: u32 = 1;
const MAX_CPUID_ENTRIES: usize = 256;

const KVM_EXIT_IO: u32 = 2;
const KVM_EXIT_HLT: u32 = 5;
const KVM_EXIT_MMIO: u32 = 6;
const KVM_EXIT_SHUTDOWN: u32 = 8;
const KVM_EXIT_FAIL_ENTRY: u32 = 9;
const KVM_EXIT_INTERNAL_ERROR: u32 = 17;
const KVM_EXIT_IOAPIC_EOI: u32 = 26;

const KVM_EXIT_IO_IN: u8 = 0;
const KVM_EXIT_IO_OUT: u8 = 1;

const O_RDWR: c_int = 2;
const O_CLOEXEC: c_int = 0o200_0000;
const PROT_READ: c_int = 1;
const PROT_WRITE: c_int = 2;
const MAP_SHARED: c_int = 1;

const DEV_KVM: &[u8] = b"/dev/kvm\0";

const fn kvm_io(nr: u32) -> c_ulong {
    (0xAE00_u32 | nr) as c_ulong
}

const fn kvm_ior<T>(nr: u32) -> c_ulong {
    let dir = 2_u32 << 30;
    let sz = (size_of::<T>() as u32) << 16;
    (dir | sz | 0xAE00_u32 | nr) as c_ulong
}

const fn kvm_iow<T>(nr: u32) -> c_ulong {
    let dir = 1_u32 << 30;
    let sz = (size_of::<T>() as u32) << 16;
    (dir | sz | 0xAE00_u32 | nr) as c_ulong
}

const fn kvm_iowr<T>(nr: u32) -> c_ulong {
    let dir = 3_u32 << 30;
    let sz = (size_of::<T>() as u32) << 16;
    (dir | sz | 0xAE00_u32 | nr) as c_ulong
}

const KVM_GET_API_VERSION: c_ulong = kvm_io(0x00);
const KVM_CREATE_VM: c_ulong = kvm_io(0x01);
const KVM_CHECK_EXTENSION: c_ulong = kvm_io(0x03);
const KVM_GET_VCPU_MMAP_SIZE: c_ulong = kvm_io(0x04);
const KVM_GET_SUPPORTED_CPUID: c_ulong = kvm_iowr::<KvmCpuidHeader>(0x05);
const KVM_CREATE_VCPU: c_ulong = kvm_io(0x41);
const KVM_SET_USER_MEMORY_REGION: c_ulong = kvm_iow::<KvmUserspaceMemoryRegion>(0x46);
const KVM_RUN: c_ulong = kvm_io(0x80);
const KVM_GET_REGS: c_ulong = kvm_ior::<KvmRegs>(0x81);
const KVM_SET_REGS: c_ulong = kvm_iow::<KvmRegs>(0x82);
const KVM_GET_SREGS: c_ulong = kvm_ior::<KvmSregs>(0x83);
const KVM_SET_SREGS: c_ulong = kvm_iow::<KvmSregs>(0x84);
const KVM_SET_CPUID2: c_ulong = kvm_iow::<KvmCpuidHeader>(0x90);
const KVM_ENABLE_CAP: c_ulong = kvm_iow::<KvmEnableCap>(0xA3);
const KVM_SIGNAL_MSI: c_ulong = kvm_iow::<KvmMsi>(0xA5);

extern "C" {
    fn open(path: *const c_char, oflag: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        offset: i64,
    ) -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> c_int;
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KvmUserspaceMemoryRegion {
    slot: u32,
    flags: u32,
    guest_phys_addr: u64,
    memory_size: u64,
    userspace_addr: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KvmCpuidHeader {
    nent: u32,
    padding: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KvmCpuidEntry2 {
    function: u32,
    index: u32,
    flags: u32,
    eax: u32,
    ebx: u32,
    ecx: u32,
    edx: u32,
    padding: [u32; 3],
}

#[repr(C)]
#[derive(Debug, Clone)]
struct KvmCpuid2Buffer {
    header: KvmCpuidHeader,
    entries: [KvmCpuidEntry2; MAX_CPUID_ENTRIES],
}

fn patch_cpuid_for_vcpu(base: &KvmCpuid2Buffer, vcpu_id: u32) -> KvmCpuid2Buffer {
    let mut patched = base.clone();
    let count = usize::try_from(patched.header.nent)
        .unwrap_or(0)
        .min(MAX_CPUID_ENTRIES);
    for entry in &mut patched.entries[..count] {
        match entry.function {
            0x0000_0001 => {
                // Set Initial APIC ID (EBX[31:24]) and logical processor count >= 1 (EBX[23:16]).
                let max_logical = ((entry.ebx >> 16) & 0xFF).max(1);
                entry.ebx =
                    (entry.ebx & 0x0000_FFFF) | (max_logical << 16) | ((vcpu_id & 0xFF) << 24);
            }
            0x0000_000B | 0x0000_001F => {
                // Extended topology x2APIC ID in EDX matches vCPU ID.
                entry.edx = vcpu_id;
            }
            _ => {}
        }
    }
    patched
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KvmRegs {
    rax: u64,
    rbx: u64,
    rcx: u64,
    rdx: u64,
    rsi: u64,
    rdi: u64,
    rsp: u64,
    rbp: u64,
    r8: u64,
    r9: u64,
    r10: u64,
    r11: u64,
    r12: u64,
    r13: u64,
    r14: u64,
    r15: u64,
    rip: u64,
    rflags: u64,
}

impl From<&StandardRegs> for KvmRegs {
    fn from(regs: &StandardRegs) -> Self {
        Self {
            rax: regs.rax,
            rbx: regs.rbx,
            rcx: regs.rcx,
            rdx: regs.rdx,
            rsi: regs.rsi,
            rdi: regs.rdi,
            rsp: regs.rsp,
            rbp: regs.rbp,
            r8: regs.r8,
            r9: regs.r9,
            r10: regs.r10,
            r11: regs.r11,
            r12: regs.r12,
            r13: regs.r13,
            r14: regs.r14,
            r15: regs.r15,
            rip: regs.rip,
            rflags: regs.rflags,
        }
    }
}

impl From<KvmRegs> for StandardRegs {
    fn from(raw: KvmRegs) -> Self {
        Self {
            rax: raw.rax,
            rbx: raw.rbx,
            rcx: raw.rcx,
            rdx: raw.rdx,
            rsi: raw.rsi,
            rdi: raw.rdi,
            rsp: raw.rsp,
            rbp: raw.rbp,
            r8: raw.r8,
            r9: raw.r9,
            r10: raw.r10,
            r11: raw.r11,
            r12: raw.r12,
            r13: raw.r13,
            r14: raw.r14,
            r15: raw.r15,
            rip: raw.rip,
            rflags: raw.rflags,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KvmSegment {
    base: u64,
    limit: u32,
    selector: u16,
    type_: u8,
    present: u8,
    dpl: u8,
    db: u8,
    s: u8,
    l: u8,
    g: u8,
    avl: u8,
    unusable: u8,
    padding: u8,
}

impl From<&SegmentReg> for KvmSegment {
    fn from(seg: &SegmentReg) -> Self {
        Self {
            base: seg.base,
            limit: seg.limit,
            selector: seg.selector,
            type_: seg.type_,
            present: u8::from(seg.present),
            dpl: seg.dpl,
            db: u8::from(seg.db),
            s: u8::from(seg.s),
            l: u8::from(seg.l),
            g: u8::from(seg.g),
            avl: u8::from(seg.avl),
            unusable: u8::from(!seg.present),
            padding: 0,
        }
    }
}

impl From<KvmSegment> for SegmentReg {
    fn from(raw: KvmSegment) -> Self {
        Self {
            base: raw.base,
            limit: raw.limit,
            selector: raw.selector,
            type_: raw.type_,
            present: raw.present != 0 && raw.unusable == 0,
            dpl: raw.dpl,
            db: raw.db != 0,
            s: raw.s != 0,
            l: raw.l != 0,
            g: raw.g != 0,
            avl: raw.avl != 0,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KvmDtable {
    base: u64,
    limit: u16,
    padding: [u16; 3],
}

impl From<&DescriptorTable> for KvmDtable {
    fn from(dt: &DescriptorTable) -> Self {
        Self {
            base: dt.base,
            limit: dt.limit,
            padding: [0; 3],
        }
    }
}

impl From<KvmDtable> for DescriptorTable {
    fn from(raw: KvmDtable) -> Self {
        Self {
            base: raw.base,
            limit: raw.limit,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KvmSregs {
    cs: KvmSegment,
    ds: KvmSegment,
    es: KvmSegment,
    fs: KvmSegment,
    gs: KvmSegment,
    ss: KvmSegment,
    tr: KvmSegment,
    ldt: KvmSegment,
    gdt: KvmDtable,
    idt: KvmDtable,
    cr0: u64,
    cr2: u64,
    cr3: u64,
    cr4: u64,
    cr8: u64,
    efer: u64,
    apic_base: u64,
    interrupt_bitmap: [u64; 4],
}

impl From<KvmSregs> for SpecialRegs {
    fn from(raw: KvmSregs) -> Self {
        Self {
            cs: raw.cs.into(),
            ds: raw.ds.into(),
            es: raw.es.into(),
            fs: raw.fs.into(),
            gs: raw.gs.into(),
            ss: raw.ss.into(),
            tr: raw.tr.into(),
            ldt: raw.ldt.into(),
            gdt: raw.gdt.into(),
            idt: raw.idt.into(),
            cr0: raw.cr0,
            cr2: raw.cr2,
            cr3: raw.cr3,
            cr4: raw.cr4,
            cr8: raw.cr8,
            efer: raw.efer,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct KvmRunIo {
    direction: u8,
    size: u8,
    port: u16,
    count: u32,
    data_offset: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct KvmRunMmio {
    phys_addr: u64,
    data: [u8; 8],
    len: u32,
    is_write: u8,
    padding: [u8; 3],
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct KvmRunFailEntry {
    hardware_entry_failure_reason: u64,
    cpu: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct KvmEnableCap {
    cap: u32,
    flags: u32,
    args: [u64; 4],
    pad: [u8; 64],
}

impl Default for KvmEnableCap {
    fn default() -> Self {
        Self {
            cap: 0,
            flags: 0,
            args: [0; 4],
            pad: [0; 64],
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KvmMsi {
    address_lo: u32,
    address_hi: u32,
    data: u32,
    flags: u32,
    devid: u32,
    pad: [u8; 12],
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct KvmRunInternalError {
    suberror: u32,
    ndata: u32,
    data: [u64; 16],
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct KvmRunIoapicEoi {
    vector: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
union KvmRunExitUnion {
    io: KvmRunIo,
    mmio: KvmRunMmio,
    fail_entry: KvmRunFailEntry,
    internal: KvmRunInternalError,
    eoi: KvmRunIoapicEoi,
    padding: [u8; 256],
}

fn apply_special_regs_to_kvm_sregs(raw: &mut KvmSregs, sregs: &SpecialRegs) {
    raw.cs = KvmSegment::from(&sregs.cs);
    raw.ds = KvmSegment::from(&sregs.ds);
    raw.es = KvmSegment::from(&sregs.es);
    raw.fs = KvmSegment::from(&sregs.fs);
    raw.gs = KvmSegment::from(&sregs.gs);
    raw.ss = KvmSegment::from(&sregs.ss);
    raw.tr = KvmSegment::from(&sregs.tr);
    raw.ldt = KvmSegment::from(&sregs.ldt);
    raw.gdt = KvmDtable::from(&sregs.gdt);
    raw.idt = KvmDtable::from(&sregs.idt);
    raw.cr0 = sregs.cr0;
    raw.cr2 = sregs.cr2;
    raw.cr3 = sregs.cr3;
    raw.cr4 = sregs.cr4;
    raw.cr8 = sregs.cr8;
    raw.efer = sregs.efer;
}

#[repr(C)]
struct KvmRun {
    request_interrupt_window: u8,
    immediate_exit: u8,
    padding1: [u8; 6],
    exit_reason: u32,
    ready_for_interrupt_injection: u8,
    if_flag: u8,
    flags: u16,
    cr8: u64,
    apic_base: u64,
    exit: KvmRunExitUnion,
}

#[derive(Debug)]
struct KvmFd(c_int);

impl KvmFd {
    fn from_raw(fd: c_int) -> Option<Self> {
        if fd >= 0 {
            Some(Self(fd))
        } else {
            None
        }
    }

    fn raw(&self) -> c_int {
        self.0
    }

    fn close_now(&mut self) {
        if self.0 >= 0 {
            // SAFETY: `self.0` is a valid non-negative file descriptor owned exclusively by `KvmFd`.
            unsafe {
                close(self.0);
            }
            self.0 = -1;
        }
    }
}

impl Drop for KvmFd {
    fn drop(&mut self) {
        self.close_now();
    }
}

macro_rules! kvm_errno_context {
    ($op:literal, $code:expr) => {
        match $code {
            1 => concat!("EPERM in ", $op),
            2 => concat!("ENOENT in ", $op),
            4 => concat!("EINTR in ", $op),
            5 => concat!("EIO in ", $op),
            9 => concat!("EBADF in ", $op),
            11 => concat!("EAGAIN in ", $op),
            12 => concat!("ENOMEM in ", $op),
            13 => concat!("EACCES in ", $op),
            14 => concat!("EFAULT in ", $op),
            16 => concat!("EBUSY in ", $op),
            17 => concat!("EEXIST in ", $op),
            19 => concat!("ENODEV in ", $op),
            22 => concat!("EINVAL in ", $op),
            24 => concat!("EMFILE in ", $op),
            28 => concat!("ENOSPC in ", $op),
            38 => concat!("ENOSYS in ", $op),
            95 => concat!("EOPNOTSUPP in ", $op),
            _ => concat!("ERRNO in ", $op),
        }
    };
}

macro_rules! kvm_backend_err {
    ($op:literal, $code:expr) => {{
        let code: i32 = $code;
        HvError::BackendFailure {
            code,
            context: kvm_errno_context!($op, code),
        }
    }};
    ($op:literal) => {{
        let code = io::Error::last_os_error().raw_os_error().unwrap_or(-1);
        kvm_backend_err!($op, code)
    }};
}

/// Linux KVM hypervisor backend (`/dev/kvm`).
///
/// Uses direct `extern "C"` POSIX/glibc symbols (`open`, `close`, `ioctl`, `mmap`, `munmap`)
/// linked by `std` as an interim zero-crate FFI layer while `ADR-0008` crate selection
/// (`libc` vs `rust-vmm`) awaits owner confirmation.
#[derive(Debug)]
pub struct KvmHypervisor {
    kvm_fd: KvmFd,
    vcpu_mmap_size: usize,
}

impl KvmHypervisor {
    /// Opens `/dev/kvm`, verifies API version 12 and `KVM_CAP_USER_MEMORY`, and reads mmap size.
    pub fn open() -> HvResult<Self> {
        // SAFETY: `DEV_KVM` is a static NUL-terminated ASCII path and `O_RDWR | O_CLOEXEC`
        // takes no mode argument.
        let fd = unsafe { open(DEV_KVM.as_ptr().cast::<c_char>(), O_RDWR | O_CLOEXEC) };
        let Some(kvm_fd) = KvmFd::from_raw(fd) else {
            return Err(kvm_backend_err!("open(/dev/kvm)"));
        };

        // Kernel expects 3rd arg: `0` (`c_ulong`; non-zero fails with EINVAL).
        // SAFETY: `kvm_fd` is open and `KVM_GET_API_VERSION` takes integer `0`.
        let api_version = unsafe { ioctl(kvm_fd.raw(), KVM_GET_API_VERSION, 0 as c_ulong) };
        if api_version < 0 {
            return Err(kvm_backend_err!("KVM_GET_API_VERSION"));
        }
        if api_version != KVM_API_VERSION {
            return Err(HvError::UnsupportedApiVersion {
                found: api_version,
                expected: KVM_API_VERSION,
            });
        }

        // Kernel expects 3rd arg: extension number `KVM_CAP_USER_MEMORY` (`c_ulong`).
        // SAFETY: `kvm_fd` is open and `KVM_CHECK_EXTENSION` takes a `c_ulong` capability ID.
        let cap = unsafe { ioctl(kvm_fd.raw(), KVM_CHECK_EXTENSION, KVM_CAP_USER_MEMORY) };
        if cap < 0 {
            return Err(kvm_backend_err!("KVM_CHECK_EXTENSION"));
        }
        if cap == 0 {
            return Err(HvError::BackendFailure {
                code: 0,
                context: "KVM_CAP_USER_MEMORY unsupported in KVM_CHECK_EXTENSION",
            });
        }

        // Kernel expects 3rd arg: `0` (`c_ulong`).
        // SAFETY: `kvm_fd` is open and `KVM_GET_VCPU_MMAP_SIZE` takes integer `0`.
        let mmap_size_raw = unsafe { ioctl(kvm_fd.raw(), KVM_GET_VCPU_MMAP_SIZE, 0 as c_ulong) };
        if mmap_size_raw < 0 {
            return Err(kvm_backend_err!("KVM_GET_VCPU_MMAP_SIZE"));
        }
        let Ok(vcpu_mmap_size) = usize::try_from(mmap_size_raw) else {
            return Err(HvError::BackendFailure {
                code: -1,
                context: "KVM_GET_VCPU_MMAP_SIZE negative",
            });
        };
        if vcpu_mmap_size < size_of::<KvmRun>() {
            return Err(HvError::BackendFailure {
                code: -1,
                context: "KVM_GET_VCPU_MMAP_SIZE smaller than struct kvm_run",
            });
        }

        Ok(Self {
            kvm_fd,
            vcpu_mmap_size,
        })
    }

    /// Queries KVM capability support for an extension number via `KVM_CHECK_EXTENSION`.
    pub fn check_extension(&self, cap: u32) -> HvResult<i32> {
        // Kernel expects 3rd arg: extension capability number (`c_ulong`).
        // SAFETY: `self.kvm_fd` is open and `KVM_CHECK_EXTENSION` takes a `c_ulong` extension ID.
        let rc = unsafe { ioctl(self.kvm_fd.raw(), KVM_CHECK_EXTENSION, c_ulong::from(cap)) };
        if rc < 0 {
            return Err(kvm_backend_err!("KVM_CHECK_EXTENSION"));
        }
        Ok(rc)
    }
}

impl Hypervisor for KvmHypervisor {
    type Vm = KvmVm;

    fn name(&self) -> &'static str {
        "kvm"
    }

    fn create_vm_with_config(&self, config: VmConfig) -> HvResult<Self::Vm> {
        // Kernel expects 3rd arg: machine type `0` (`c_ulong`).
        // SAFETY: `self.kvm_fd` is open and `KVM_CREATE_VM` accepts machine type `0`.
        let raw_fd = unsafe { ioctl(self.kvm_fd.raw(), KVM_CREATE_VM, 0 as c_ulong) };
        let Some(vm_fd) = KvmFd::from_raw(raw_fd) else {
            return Err(kvm_backend_err!("KVM_CREATE_VM"));
        };

        if config.enable_lapic {
            let cap_req = KvmEnableCap {
                cap: KVM_CAP_SPLIT_IRQCHIP,
                flags: 0,
                args: [KVM_SPLIT_IRQCHIP_IOAPIC_ROUTES, 0, 0, 0],
                pad: [0; 64],
            };
            let cap_ptr: *const KvmEnableCap = &cap_req;
            // SAFETY: `vm_fd` is open before creating vCPUs and `cap_ptr` is initialized stack storage.
            let cap_rc = unsafe { ioctl(vm_fd.raw(), KVM_ENABLE_CAP, cap_ptr) };
            if cap_rc < 0 {
                return Err(kvm_backend_err!("KVM_ENABLE_CAP(KVM_CAP_SPLIT_IRQCHIP)"));
            }
        }

        // Query host-supported CPUID entries so new vCPUs expose Long Mode (`LM`) and `PAE`.
        // SAFETY: `self.kvm_fd` is open and `KVM_CHECK_EXTENSION` takes a `c_ulong` cap ID.
        let ext_cpuid = unsafe { ioctl(self.kvm_fd.raw(), KVM_CHECK_EXTENSION, KVM_CAP_EXT_CPUID) };
        let supported_cpuid = if ext_cpuid > 0 {
            let mut buf = Box::new(KvmCpuid2Buffer {
                header: KvmCpuidHeader {
                    nent: u32::try_from(MAX_CPUID_ENTRIES).unwrap_or(u32::MAX),
                    padding: 0,
                },
                entries: [KvmCpuidEntry2::default(); MAX_CPUID_ENTRIES],
            });
            let buf_ptr: *mut KvmCpuid2Buffer = &mut *buf;
            // SAFETY: `self.kvm_fd` is open and `buf_ptr` points to a contiguous
            // `KvmCpuidHeader` followed by `MAX_CPUID_ENTRIES` `KvmCpuidEntry2` slots.
            let cpuid_rc = unsafe { ioctl(self.kvm_fd.raw(), KVM_GET_SUPPORTED_CPUID, buf_ptr) };
            if cpuid_rc < 0 {
                return Err(kvm_backend_err!("KVM_GET_SUPPORTED_CPUID"));
            }
            Some(buf)
        } else {
            None
        };

        Ok(KvmVm {
            inner: Arc::new(Mutex::new(KvmVmInner {
                vm_fd,
                vcpu_mmap_size: self.vcpu_mmap_size,
                lapic_enabled: config.enable_lapic,
                supported_cpuid,
                slots: BTreeMap::new(),
                vcpu_ids: BTreeSet::new(),
            })),
        })
    }
}

#[derive(Debug)]
struct MappedKvmSlot {
    region: MemoryRegion,
    _backing: HostMemory,
}

#[derive(Debug)]
struct KvmVmInner {
    vm_fd: KvmFd,
    vcpu_mmap_size: usize,
    lapic_enabled: bool,
    supported_cpuid: Option<Box<KvmCpuid2Buffer>>,
    slots: BTreeMap<u32, MappedKvmSlot>,
    vcpu_ids: BTreeSet<u32>,
}

impl Drop for KvmVmInner {
    fn drop(&mut self) {
        for (&slot, mapped) in &self.slots {
            let req = KvmUserspaceMemoryRegion {
                slot,
                flags: 0,
                guest_phys_addr: mapped.region.guest_addr,
                memory_size: 0,
                userspace_addr: 0,
            };
            let req_ptr: *const KvmUserspaceMemoryRegion = &req;
            // Kernel expects 3rd arg: `*const KvmUserspaceMemoryRegion` (32-byte unmap struct).
            // SAFETY: `self.vm_fd` is open and `req_ptr` is initialized on the stack.
            let _ = unsafe { ioctl(self.vm_fd.raw(), KVM_SET_USER_MEMORY_REGION, req_ptr) };
        }
        self.vm_fd.close_now();
        self.slots.clear();
    }
}

/// Linux KVM virtual machine partition.
#[derive(Debug)]
pub struct KvmVm {
    inner: Arc<Mutex<KvmVmInner>>,
}

#[derive(Debug, Clone)]
struct KvmInterruptInjector {
    inner: Arc<Mutex<KvmVmInner>>,
}

fn send_kvm_msi(inner: &Mutex<KvmVmInner>, msg: InterruptMessage) -> HvResult<()> {
    let guard = inner.lock().unwrap_or_else(|e| e.into_inner());
    if !guard.lapic_enabled {
        return Err(HvError::BackendFailure {
            code: 22,
            context: "inject_interrupt requires VmConfig::with_lapic()",
        });
    }
    let (address_lo, data) = msg.to_x86_msi_pair();
    let msi = KvmMsi {
        address_lo,
        address_hi: 0,
        data,
        flags: 0,
        devid: 0,
        pad: [0; 12],
    };
    let msi_ptr: *const KvmMsi = &msi;
    // SAFETY: `guard.vm_fd` is open with split-irqchip enabled and `msi_ptr` is initialized.
    let rc = unsafe { ioctl(guard.vm_fd.raw(), KVM_SIGNAL_MSI, msi_ptr) };
    if rc < 0 {
        return Err(kvm_backend_err!("KVM_SIGNAL_MSI"));
    }
    Ok(())
}

impl InterruptInjector for KvmInterruptInjector {
    fn inject_interrupt(&self, msg: InterruptMessage) -> HvResult<()> {
        send_kvm_msi(&self.inner, msg)
    }
}

impl VirtualMachine for KvmVm {
    type Vcpu = KvmVcpu;

    fn map_memory(
        &mut self,
        slot: u32,
        guest_addr: u64,
        backing: HostMemory,
        perms: MemoryPermissions,
    ) -> HvResult<()> {
        if !guest_addr.is_multiple_of(PAGE_SIZE as u64) {
            return Err(HvError::InvalidMemoryMapping(
                "guest_addr must be 4096-byte page aligned for KVM",
            ));
        }
        let size = backing.len();
        if size == 0 || !size.is_multiple_of(PAGE_SIZE) {
            return Err(HvError::InvalidMemoryMapping(
                "KVM memory size must be a non-zero multiple of 4096 bytes",
            ));
        }
        let userspace_addr = backing.as_kvm_userspace_addr();
        if !userspace_addr.is_multiple_of(PAGE_SIZE as u64) {
            return Err(HvError::InvalidMemoryMapping(
                "host backing pointer must be 4096-byte aligned for KVM",
            ));
        }
        let size_u64 = u64::try_from(size)
            .map_err(|_| HvError::InvalidMemoryMapping("memory size overflows u64"))?;

        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let existing: Vec<MemoryRegion> = guard.slots.values().map(|s| s.region).collect();
        let candidate = MemoryRegion {
            slot,
            guest_addr,
            size,
            perms,
        };
        validate_mapping(&existing, &candidate)?;

        let req = KvmUserspaceMemoryRegion {
            slot,
            flags: if perms.write { 0 } else { KVM_MEM_READONLY },
            guest_phys_addr: guest_addr,
            memory_size: size_u64,
            userspace_addr,
        };
        let req_ptr: *const KvmUserspaceMemoryRegion = &req;
        // Kernel expects 3rd arg: `*const KvmUserspaceMemoryRegion` (32-byte initialized struct).
        // SAFETY: `guard.vm_fd` is open, `req_ptr` is initialized, and `backing` stays retained in
        // `guard.slots` until KVM unmaps the slot or `KvmVmInner` drops.
        let rc = unsafe { ioctl(guard.vm_fd.raw(), KVM_SET_USER_MEMORY_REGION, req_ptr) };
        if rc < 0 {
            return Err(kvm_backend_err!("KVM_SET_USER_MEMORY_REGION"));
        }

        guard.slots.insert(
            slot,
            MappedKvmSlot {
                region: candidate,
                _backing: backing,
            },
        );
        Ok(())
    }

    fn unmap_memory(&mut self, slot: u32) -> HvResult<()> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let Some(existing) = guard.slots.get(&slot) else {
            return Err(HvError::SlotNotMapped(slot));
        };

        let req = KvmUserspaceMemoryRegion {
            slot,
            flags: 0,
            guest_phys_addr: existing.region.guest_addr,
            memory_size: 0,
            userspace_addr: 0,
        };
        let req_ptr: *const KvmUserspaceMemoryRegion = &req;
        // Kernel expects 3rd arg: `*const KvmUserspaceMemoryRegion` (`memory_size = 0` unmaps).
        // SAFETY: `guard.vm_fd` is open and `req_ptr` is initialized with zero memory_size.
        let rc = unsafe { ioctl(guard.vm_fd.raw(), KVM_SET_USER_MEMORY_REGION, req_ptr) };
        if rc < 0 {
            return Err(kvm_backend_err!("KVM_SET_USER_MEMORY_REGION"));
        }

        guard.slots.remove(&slot);
        Ok(())
    }

    fn create_vcpu(&mut self, id: u32) -> HvResult<Self::Vcpu> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.vcpu_ids.contains(&id) {
            return Err(HvError::VcpuAlreadyExists(id));
        }

        // Kernel expects 3rd arg: vCPU slot/index (`c_ulong`).
        // SAFETY: `guard.vm_fd` is open and `KVM_CREATE_VCPU` accepts a `c_ulong` vCPU ID.
        let raw_vcpu = unsafe { ioctl(guard.vm_fd.raw(), KVM_CREATE_VCPU, c_ulong::from(id)) };
        let Some(vcpu_fd) = KvmFd::from_raw(raw_vcpu) else {
            return Err(kvm_backend_err!("KVM_CREATE_VCPU"));
        };

        if let Some(ref cpuid) = guard.supported_cpuid {
            let vcpu_cpuid = patch_cpuid_for_vcpu(cpuid, id);
            let cpuid_ptr: *const KvmCpuid2Buffer = &vcpu_cpuid;
            // SAFETY: `vcpu_fd` is open before first `KVM_RUN`, and `cpuid_ptr` holds `nent`
            // entries cloned from `KVM_GET_SUPPORTED_CPUID` with per-vCPU APIC IDs patched.
            let cpuid_rc = unsafe { ioctl(vcpu_fd.raw(), KVM_SET_CPUID2, cpuid_ptr) };
            if cpuid_rc < 0 {
                return Err(kvm_backend_err!("KVM_SET_CPUID2"));
            }
        }

        let mmap_len = guard.vcpu_mmap_size;
        // SAFETY: `vcpu_fd` is an open KVM vCPU descriptor and `mmap_len >= size_of::<KvmRun>()`.
        let mapped = unsafe {
            mmap(
                ptr::null_mut(),
                mmap_len,
                PROT_READ | PROT_WRITE,
                MAP_SHARED,
                vcpu_fd.raw(),
                0,
            )
        };
        if (mapped as isize) == -1 {
            return Err(kvm_backend_err!("mmap(kvm_run)"));
        }

        guard.vcpu_ids.insert(id);
        Ok(KvmVcpu {
            id,
            vcpu_fd,
            kvm_run: mapped.cast::<KvmRun>(),
            mmap_len,
            pending_read: None,
            _vm_keepalive: Arc::clone(&self.inner),
        })
    }

    fn inject_interrupt(&mut self, msg: InterruptMessage) -> HvResult<()> {
        send_kvm_msi(&self.inner, msg)
    }

    fn interrupt_injector(&self) -> Arc<dyn InterruptInjector> {
        Arc::new(KvmInterruptInjector {
            inner: Arc::clone(&self.inner),
        })
    }
}

#[derive(Debug, Clone, Copy)]
enum PendingKvmRead {
    PioIn { data_offset: usize, size: u8 },
    MmioRead { len: u8 },
}

/// Linux KVM virtual processor handle.
#[derive(Debug)]
pub struct KvmVcpu {
    id: u32,
    vcpu_fd: KvmFd,
    kvm_run: *mut KvmRun,
    mmap_len: usize,
    pending_read: Option<PendingKvmRead>,
    _vm_keepalive: Arc<Mutex<KvmVmInner>>,
}

impl Drop for KvmVcpu {
    fn drop(&mut self) {
        if !self.kvm_run.is_null() {
            // SAFETY: `self.kvm_run` was returned by `mmap` with length `self.mmap_len`.
            unsafe {
                munmap(self.kvm_run.cast::<c_void>(), self.mmap_len);
            }
            self.kvm_run = ptr::null_mut();
        }
        self.vcpu_fd.close_now();
    }
}

impl Vcpu for KvmVcpu {
    fn id(&self) -> u32 {
        self.id
    }

    fn run(&mut self) -> HvResult<VmExit> {
        self.pending_read = None;

        loop {
            // Kernel expects 3rd arg: `0` (`c_ulong`).
            // SAFETY: `self.vcpu_fd` is open and `self.kvm_run` stays validly mapped across `KVM_RUN`.
            let rc = unsafe { ioctl(self.vcpu_fd.raw(), KVM_RUN, 0 as c_ulong) };
            if rc == 0 {
                break;
            }
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            let code = err.raw_os_error().unwrap_or(-1);
            return Err(kvm_backend_err!("KVM_RUN", code));
        }

        // SAFETY: Kernel `KVM_RUN` completed cleanly and populated `self.kvm_run`.
        let exit_reason = unsafe { (*self.kvm_run).exit_reason };
        match exit_reason {
            KVM_EXIT_IO => {
                // SAFETY: `exit_reason == KVM_EXIT_IO` makes the `exit.io` union variant active.
                let io_info = unsafe { (*self.kvm_run).exit.io };
                let Ok(data_offset) = usize::try_from(io_info.data_offset) else {
                    return Err(HvError::BackendFailure {
                        code: -1,
                        context: "kvm_run io.data_offset overflow",
                    });
                };
                let len = usize::from(io_info.size);
                if len == 0 || len > 4 || data_offset.saturating_add(len) > self.mmap_len {
                    return Err(HvError::BackendFailure {
                        code: -1,
                        context: "kvm_run io payload outside mmap bounds",
                    });
                }

                match io_info.direction {
                    KVM_EXIT_IO_IN => {
                        self.pending_read = Some(PendingKvmRead::PioIn {
                            data_offset,
                            size: io_info.size,
                        });
                        Ok(VmExit::Pio {
                            direction: IoDirection::In,
                            port: io_info.port,
                            size: io_info.size,
                            value: 0,
                        })
                    }
                    KVM_EXIT_IO_OUT => {
                        let mut buf = [0_u8; 4];
                        // SAFETY: `data_offset..data_offset+len` was bounds-checked against `self.mmap_len`.
                        let src = unsafe { self.kvm_run.cast::<u8>().add(data_offset) };
                        // SAFETY: `src` and stack `buf` are non-overlapping and valid for `len <= 4` bytes.
                        unsafe {
                            ptr::copy_nonoverlapping(src, buf.as_mut_ptr(), len);
                        }
                        Ok(VmExit::Pio {
                            direction: IoDirection::Out,
                            port: io_info.port,
                            size: io_info.size,
                            value: u32::from_le_bytes(buf),
                        })
                    }
                    _ => Ok(VmExit::Unhandled {
                        reason: exit_reason,
                        detail: "unexpected KVM_EXIT_IO direction",
                    }),
                }
            }
            KVM_EXIT_MMIO => {
                // SAFETY: `exit_reason == KVM_EXIT_MMIO` makes the `exit.mmio` union variant active.
                let mmio = unsafe { (*self.kvm_run).exit.mmio };
                if mmio.len == 0 || mmio.len > 8 {
                    return Err(HvError::BackendFailure {
                        code: -1,
                        context: "kvm_run mmio.len outside 1..=8",
                    });
                }
                let size = mmio.len as u8;
                if mmio.is_write != 0 {
                    let mut buf = [0_u8; 8];
                    let copy_len = usize::from(size);
                    buf[..copy_len].copy_from_slice(&mmio.data[..copy_len]);
                    Ok(VmExit::Mmio {
                        is_write: true,
                        addr: mmio.phys_addr,
                        size,
                        value: u64::from_le_bytes(buf),
                    })
                } else {
                    self.pending_read = Some(PendingKvmRead::MmioRead { len: size });
                    Ok(VmExit::Mmio {
                        is_write: false,
                        addr: mmio.phys_addr,
                        size,
                        value: 0,
                    })
                }
            }
            KVM_EXIT_HLT => Ok(VmExit::Hlt),
            KVM_EXIT_SHUTDOWN => Ok(VmExit::Shutdown),
            KVM_EXIT_IOAPIC_EOI => {
                // SAFETY: `exit_reason == KVM_EXIT_IOAPIC_EOI` makes `exit.eoi` active.
                let eoi = unsafe { (*self.kvm_run).exit.eoi };
                Ok(VmExit::IoapicEoi { vector: eoi.vector })
            }
            KVM_EXIT_FAIL_ENTRY => {
                // SAFETY: `exit_reason == KVM_EXIT_FAIL_ENTRY` makes `exit.fail_entry` active.
                let fail = unsafe { (*self.kvm_run).exit.fail_entry };
                Err(HvError::FailEntry {
                    hardware_entry_failure_reason: fail.hardware_entry_failure_reason,
                    cpu: fail.cpu,
                })
            }
            KVM_EXIT_INTERNAL_ERROR => {
                // SAFETY: `exit_reason == KVM_EXIT_INTERNAL_ERROR` makes `exit.internal` active.
                let internal = unsafe { (*self.kvm_run).exit.internal };
                Err(HvError::InternalError {
                    suberror: internal.suberror,
                    ndata: internal.ndata,
                    data: [
                        internal.data[0],
                        internal.data[1],
                        internal.data[2],
                        internal.data[3],
                    ],
                })
            }
            other => Ok(VmExit::Unhandled {
                reason: other,
                detail: "untranslated KVM_EXIT reason",
            }),
        }
    }

    fn complete_mmio_read(&mut self, value: u64) -> HvResult<()> {
        let Some(PendingKvmRead::MmioRead { len }) = self.pending_read.take() else {
            return Err(HvError::BackendFailure {
                code: -1,
                context: "complete_mmio_read called without pending KVM MMIO read",
            });
        };
        let value_bytes = value.to_le_bytes();
        let copy_len = usize::from(len).min(8);
        // SAFETY: `self.kvm_run` is valid mmap'd storage with `exit.mmio` active.
        unsafe {
            let mmio = &mut (*self.kvm_run).exit.mmio;
            mmio.data[..copy_len].copy_from_slice(&value_bytes[..copy_len]);
        }
        Ok(())
    }

    fn get_regs(&self) -> HvResult<StandardRegs> {
        let mut raw = KvmRegs::default();
        let regs_ptr: *mut KvmRegs = &mut raw;
        // Kernel expects 3rd arg: `*mut KvmRegs` (144-byte writable output struct).
        // SAFETY: `self.vcpu_fd` is open and `regs_ptr` is writable stack storage for `KVM_GET_REGS`.
        let rc = unsafe { ioctl(self.vcpu_fd.raw(), KVM_GET_REGS, regs_ptr) };
        if rc < 0 {
            return Err(kvm_backend_err!("KVM_GET_REGS"));
        }
        Ok(StandardRegs::from(raw))
    }

    fn set_regs(&mut self, regs: &StandardRegs) -> HvResult<()> {
        let raw = KvmRegs::from(regs);
        let regs_ptr: *const KvmRegs = &raw;
        // Kernel expects 3rd arg: `*const KvmRegs` (144-byte initialized input struct).
        // SAFETY: `self.vcpu_fd` is open and `regs_ptr` is initialized stack storage for `KVM_SET_REGS`.
        let rc = unsafe { ioctl(self.vcpu_fd.raw(), KVM_SET_REGS, regs_ptr) };
        if rc < 0 {
            return Err(kvm_backend_err!("KVM_SET_REGS"));
        }

        if let Some(pending) = self.pending_read.take() {
            let value_bytes = regs.rax.to_le_bytes();
            match pending {
                PendingKvmRead::PioIn { data_offset, size } => {
                    let len = usize::from(size);
                    if len <= value_bytes.len() && data_offset.saturating_add(len) <= self.mmap_len
                    {
                        // SAFETY: `data_offset..data_offset+len` was bounds-checked against `self.mmap_len`.
                        let dst = unsafe { self.kvm_run.cast::<u8>().add(data_offset) };
                        // SAFETY: `value_bytes[..len]` and `dst` are valid and non-overlapping.
                        unsafe {
                            ptr::copy_nonoverlapping(value_bytes.as_ptr(), dst, len);
                        }
                    }
                }
                PendingKvmRead::MmioRead { len } => {
                    let copy_len = usize::from(len).min(8);
                    // SAFETY: `self.kvm_run` is valid mmap'd storage with `exit.mmio` active.
                    unsafe {
                        let mmio = &mut (*self.kvm_run).exit.mmio;
                        mmio.data[..copy_len].copy_from_slice(&value_bytes[..copy_len]);
                    }
                }
            }
        }

        Ok(())
    }

    fn get_sregs(&self) -> HvResult<SpecialRegs> {
        let mut raw = KvmSregs::default();
        let sregs_ptr: *mut KvmSregs = &mut raw;
        // Kernel expects 3rd arg: `*mut KvmSregs` (312-byte writable output struct).
        // SAFETY: `self.vcpu_fd` is open and `sregs_ptr` is writable storage for `KVM_GET_SREGS`.
        let rc = unsafe { ioctl(self.vcpu_fd.raw(), KVM_GET_SREGS, sregs_ptr) };
        if rc < 0 {
            return Err(kvm_backend_err!("KVM_GET_SREGS"));
        }
        Ok(SpecialRegs::from(raw))
    }

    fn set_sregs(&mut self, sregs: &SpecialRegs) -> HvResult<()> {
        if let Err(rule_msg) = check_sregs_kernel_rules(sregs) {
            return Err(HvError::InvalidSpecialRegs {
                code: 22,
                context: rule_msg,
                cr0: sregs.cr0,
                cr3: sregs.cr3,
                cr4: sregs.cr4,
                efer: sregs.efer,
                cs_l: sregs.cs.l,
            });
        }

        let mut raw = KvmSregs::default();
        let sregs_get_ptr: *mut KvmSregs = &mut raw;
        // Kernel expects 3rd arg: `*mut KvmSregs` (312-byte writable output struct).
        // SAFETY: Preserve KVM-managed `apic_base` and `interrupt_bitmap` fields before updating.
        let get_rc = unsafe { ioctl(self.vcpu_fd.raw(), KVM_GET_SREGS, sregs_get_ptr) };
        if get_rc < 0 {
            return Err(kvm_backend_err!("KVM_GET_SREGS"));
        }

        apply_special_regs_to_kvm_sregs(&mut raw, sregs);

        let sregs_set_ptr: *const KvmSregs = &raw;
        // Kernel expects 3rd arg: `*const KvmSregs` (312-byte initialized input struct).
        // SAFETY: `self.vcpu_fd` is open and `sregs_set_ptr` is initialized for `KVM_SET_SREGS`.
        let rc = unsafe { ioctl(self.vcpu_fd.raw(), KVM_SET_SREGS, sregs_set_ptr) };
        if rc < 0 {
            let code = io::Error::last_os_error().raw_os_error().unwrap_or(-1);
            if code == 22 {
                return Err(HvError::InvalidSpecialRegs {
                    code,
                    context: "EINVAL in KVM_SET_SREGS",
                    cr0: raw.cr0,
                    cr3: raw.cr3,
                    cr4: raw.cr4,
                    efer: raw.efer,
                    cs_l: raw.cs.l != 0,
                });
            }
            return Err(kvm_backend_err!("KVM_SET_SREGS", code));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::mem::{offset_of, size_of};

    use super::*;
    use crate::conformance::configure_long_mode_sregs;

    #[test]
    fn kvm_uapi_struct_sizes_and_ioctls_match_linux_x86_64() {
        assert_eq!(size_of::<KvmUserspaceMemoryRegion>(), 32);
        assert_eq!(size_of::<KvmCpuidHeader>(), 8);
        assert_eq!(size_of::<KvmCpuidEntry2>(), 40);
        assert_eq!(offset_of!(KvmCpuid2Buffer, entries), 8);
        assert_eq!(size_of::<KvmRegs>(), 144);
        assert_eq!(size_of::<KvmSegment>(), 24);
        assert_eq!(size_of::<KvmDtable>(), 16);
        assert_eq!(size_of::<KvmSregs>(), 312);
        assert_eq!(offset_of!(KvmRun, exit_reason), 8);
        assert_eq!(offset_of!(KvmRun, exit), 32);
        assert_eq!(size_of::<KvmRunIo>(), 16);
        assert_eq!(size_of::<KvmRunMmio>(), 24);
        assert_eq!(size_of::<KvmRunInternalError>(), 136);
        assert_eq!(size_of::<KvmRunIoapicEoi>(), 1);
        assert_eq!(size_of::<KvmRunExitUnion>(), 256);
        assert_eq!(size_of::<KvmEnableCap>(), 104);
        assert_eq!(size_of::<KvmMsi>(), 32);

        assert_eq!(KVM_GET_API_VERSION, 0x0000_AE00);
        assert_eq!(KVM_CREATE_VM, 0x0000_AE01);
        assert_eq!(KVM_CHECK_EXTENSION, 0x0000_AE03);
        assert_eq!(KVM_CAP_USER_MEMORY, 3);
        assert_eq!(KVM_CAP_EXT_CPUID, 7);
        assert_eq!(KVM_CAP_SPLIT_IRQCHIP, 121);
        assert_eq!(KVM_EXIT_IOAPIC_EOI, 26);
        assert_eq!(KVM_GET_VCPU_MMAP_SIZE, 0x0000_AE04);
        assert_eq!(KVM_GET_SUPPORTED_CPUID, 0xC008_AE05);
        assert_eq!(KVM_CREATE_VCPU, 0x0000_AE41);
        assert_eq!(KVM_SET_USER_MEMORY_REGION, 0x4020_AE46);
        assert_eq!(KVM_RUN, 0x0000_AE80);
        assert_eq!(KVM_GET_REGS, 0x8090_AE81);
        assert_eq!(KVM_SET_REGS, 0x4090_AE82);
        assert_eq!(KVM_GET_SREGS, 0x8138_AE83);
        assert_eq!(KVM_SET_SREGS, 0x4138_AE84);
        assert_eq!(KVM_SET_CPUID2, 0x4008_AE90);
        assert_eq!(KVM_ENABLE_CAP, 0x4068_AEA3);
        assert_eq!(KVM_SIGNAL_MSI, 0x4020_AEA5);
    }

    #[test]
    fn set_sregs_rmw_preserves_kernel_managed_fields_and_long_mode_widths() {
        let mut raw = KvmSregs {
            apic_base: 0x0000_0000_FEE0_0900,
            interrupt_bitmap: [0x1111, 0x2222, 0x3333, 0x4444],
            cr0: 0x6000_0010,
            ..KvmSregs::default()
        };

        let initial = SpecialRegs::from(raw);
        let long_mode = configure_long_mode_sregs(initial, 0x1000, 0x4000);
        assert_eq!(check_sregs_kernel_rules(&long_mode), Ok(()));

        apply_special_regs_to_kvm_sregs(&mut raw, &long_mode);

        assert_eq!(raw.apic_base, 0x0000_0000_FEE0_0900);
        assert_eq!(raw.interrupt_bitmap, [0x1111, 0x2222, 0x3333, 0x4444]);
        assert_eq!(raw.cr0, 0xE000_0011);
        assert_eq!(raw.cr3, 0x1000);
        assert_eq!(raw.cr4, 0x20);
        assert_eq!(raw.efer, 0x500);
        assert_eq!(raw.cs.l, 1);
        assert_eq!(raw.cs.db, 0);
        assert_eq!(raw.cs.present, 1);
        assert_eq!(raw.cs.unusable, 0);
    }

    #[test]
    fn backend_failure_includes_errno_name_and_ioctl() {
        let einval = kvm_backend_err!("KVM_GET_API_VERSION", 22);
        assert_eq!(
            einval,
            HvError::BackendFailure {
                code: 22,
                context: "EINVAL in KVM_GET_API_VERSION",
            }
        );
        assert!(format!("{einval}").contains("0x00000016"));
        assert!(format!("{einval:?}").contains("0x00000016"));

        let eacces = kvm_backend_err!("open(/dev/kvm)", 13);
        assert_eq!(
            eacces,
            HvError::BackendFailure {
                code: 13,
                context: "EACCES in open(/dev/kvm)",
            }
        );
        assert!(format!("{eacces}").contains("0x0000000D"));
        assert!(format!("{eacces:?}").contains("0x0000000D"));
    }

    #[test]
    fn cpuid_patching_sets_per_vcpu_apic_id_and_topology_edx() {
        let mut base = KvmCpuid2Buffer {
            header: KvmCpuidHeader {
                nent: 3,
                padding: 0,
            },
            entries: [KvmCpuidEntry2::default(); MAX_CPUID_ENTRIES],
        };
        base.entries[0] = KvmCpuidEntry2 {
            function: 0x0000_0001,
            ebx: 0x0000_0800,
            ..KvmCpuidEntry2::default()
        };
        base.entries[1] = KvmCpuidEntry2 {
            function: 0x0000_000B,
            edx: 99,
            ..KvmCpuidEntry2::default()
        };
        base.entries[2] = KvmCpuidEntry2 {
            function: 0x0000_001F,
            edx: 99,
            ..KvmCpuidEntry2::default()
        };

        let patched = patch_cpuid_for_vcpu(&base, 3);
        assert_eq!(patched.entries[0].ebx >> 24, 3);
        assert_eq!((patched.entries[0].ebx >> 16) & 0xFF, 1);
        assert_eq!(patched.entries[0].ebx & 0xFFFF, 0x0800);
        assert_eq!(patched.entries[1].edx, 3);
        assert_eq!(patched.entries[2].edx, 3);
    }
}
