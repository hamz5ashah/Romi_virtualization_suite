#![allow(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::c_void;
use std::mem::{size_of, transmute, zeroed};
use std::ptr;
use std::sync::{Arc, Mutex};

use windows_sys::core::HRESULT;
use windows_sys::Win32::Foundation;
use windows_sys::Win32::System::Hypervisor;
use windows_sys::Win32::System::LibraryLoader;

use crate::error::{HvError, HvResult};
use crate::memory::{validate_mapping, HostMemory, MemoryPermissions, MemoryRegion};
use crate::mmio_decode::{apply_mmio_read_to_regs, decode_mmio_mov, GpReg, MmioDecodedOp};
use crate::regs::{DescriptorTable, SegmentReg, SpecialRegs, StandardRegs};
use crate::traits::{
    Hypervisor as HvTrait, InterruptDeliveryMode, InterruptDestinationMode, InterruptInjector,
    InterruptMessage, InterruptTriggerMode, IoDirection, Vcpu, VirtualMachine, VmConfig, VmExit,
};

const PAGE_SIZE: usize = 4096;
const ERROR_MOD_NOT_FOUND_CODE: i32 = 126;
const ERROR_PROC_NOT_FOUND_CODE: i32 = 127;
const HR_E_ACCESSDENIED_CODE: i32 = 0x8007_0005_u32 as i32;
const HR_E_OUTOFMEMORY_CODE: i32 = 0x8007_000E_u32 as i32;
const HR_E_INVALIDARG_CODE: i32 = 0x8007_0057_u32 as i32;
const HR_WHV_E_UNKNOWN_CAPABILITY_CODE: i32 = 0x8037_0300_u32 as i32;
const HR_WHV_E_INSUFFICIENT_BUFFER_CODE: i32 = 0x8037_0301_u32 as i32;
const HR_WHV_E_UNKNOWN_PROPERTY_CODE: i32 = 0x8037_0302_u32 as i32;
const HR_WHV_E_UNSUPPORTED_CAPABILITY_CODE: i32 = 0x8037_0303_u32 as i32;
const HR_WHV_E_PARTITION_PROPERTY_INVALID_CODE: i32 = 0x8037_0304_u32 as i32;
const HR_WHV_E_GPA_RANGE_NOT_FOUND_CODE: i32 = 0x8037_0305_u32 as i32;
const HR_WHV_E_VP_ALREADY_EXISTS_CODE: i32 = 0x8037_0306_u32 as i32;
const HR_WHV_E_VP_DOES_NOT_EXIST_CODE: i32 = 0x8037_0307_u32 as i32;
const HR_WHV_E_INVALID_VP_STATE_CODE: i32 = 0x8037_0308_u32 as i32;
const HR_WHV_E_INVALID_VP_REGISTER_NAME_CODE: i32 = 0x8037_0309_u32 as i32;
const HR_WHV_E_UNSUPPORTED_PROCESSOR_CONFIG_CODE: i32 = 0x8037_0310_u32 as i32;
const HR_ERROR_VID_PARTITION_ALREADY_EXISTS_CODE: i32 = 0xC037_0008_u32 as i32;
const HR_ERROR_VID_PARTITION_DOES_NOT_EXIST_CODE: i32 = 0xC037_0009_u32 as i32;
const HR_ERROR_VID_PARTITION_NAME_NOT_FOUND_CODE: i32 = 0xC037_000A_u32 as i32;

const WHP_LAPIC_MMIO_BASE: u64 = 0xFEE0_0000;
const WHP_LAPIC_MMIO_END: u64 = 0xFEE0_1000;

const GP_REG_COUNT: usize = 18;
const SREG_COUNT: usize = 16;
const NULL_PARTITION: Hypervisor::WHV_PARTITION_HANDLE = 0;

struct WhpLifecycleGuard;

static WHP_PARTITION_LOCK: Mutex<WhpLifecycleGuard> = Mutex::new(WhpLifecycleGuard);

fn whp_lifecycle_lock() -> std::sync::MutexGuard<'static, WhpLifecycleGuard> {
    WHP_PARTITION_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn validate_whp_lapic_gpa_range(lapic_enabled: bool, guest_addr: u64, size: usize) -> HvResult<()> {
    if !lapic_enabled {
        return Ok(());
    }
    let size_u64 = u64::try_from(size)
        .map_err(|_| HvError::InvalidMemoryMapping("memory size overflows u64"))?;
    let Some(end_addr) = guest_addr.checked_add(size_u64) else {
        return Err(HvError::InvalidMemoryMapping(
            "guest physical address range overflows u64",
        ));
    };
    if guest_addr < WHP_LAPIC_MMIO_END && WHP_LAPIC_MMIO_BASE < end_addr {
        return Err(HvError::InvalidMemoryMapping(
            "WHP GPA range overlaps reserved local APIC page 0xFEE00000..0xFEE01000",
        ));
    }
    Ok(())
}

type FnWHvGetCapability = unsafe extern "system" fn(
    Hypervisor::WHV_CAPABILITY_CODE,
    *mut c_void,
    u32,
    *mut u32,
) -> HRESULT;
type FnWHvCreatePartition =
    unsafe extern "system" fn(*mut Hypervisor::WHV_PARTITION_HANDLE) -> HRESULT;
type FnWHvSetPartitionProperty = unsafe extern "system" fn(
    Hypervisor::WHV_PARTITION_HANDLE,
    Hypervisor::WHV_PARTITION_PROPERTY_CODE,
    *const c_void,
    u32,
) -> HRESULT;
type FnWHvSetupPartition = unsafe extern "system" fn(Hypervisor::WHV_PARTITION_HANDLE) -> HRESULT;
type FnWHvDeletePartition = unsafe extern "system" fn(Hypervisor::WHV_PARTITION_HANDLE) -> HRESULT;
type FnWHvMapGpaRange = unsafe extern "system" fn(
    Hypervisor::WHV_PARTITION_HANDLE,
    *const c_void,
    u64,
    u64,
    Hypervisor::WHV_MAP_GPA_RANGE_FLAGS,
) -> HRESULT;
type FnWHvUnmapGpaRange =
    unsafe extern "system" fn(Hypervisor::WHV_PARTITION_HANDLE, u64, u64) -> HRESULT;
type FnWHvCreateVirtualProcessor =
    unsafe extern "system" fn(Hypervisor::WHV_PARTITION_HANDLE, u32, u32) -> HRESULT;
type FnWHvDeleteVirtualProcessor =
    unsafe extern "system" fn(Hypervisor::WHV_PARTITION_HANDLE, u32) -> HRESULT;
type FnWHvRunVirtualProcessor =
    unsafe extern "system" fn(Hypervisor::WHV_PARTITION_HANDLE, u32, *mut c_void, u32) -> HRESULT;
type FnWHvGetVirtualProcessorRegisters = unsafe extern "system" fn(
    Hypervisor::WHV_PARTITION_HANDLE,
    u32,
    *const Hypervisor::WHV_REGISTER_NAME,
    u32,
    *mut Hypervisor::WHV_REGISTER_VALUE,
) -> HRESULT;
type FnWHvSetVirtualProcessorRegisters = unsafe extern "system" fn(
    Hypervisor::WHV_PARTITION_HANDLE,
    u32,
    *const Hypervisor::WHV_REGISTER_NAME,
    u32,
    *const Hypervisor::WHV_REGISTER_VALUE,
) -> HRESULT;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct WhpInterruptControl {
    control: u64,
    destination: u32,
    vector: u32,
}

const _: () =
    assert!(size_of::<WhpInterruptControl>() == size_of::<Hypervisor::WHV_INTERRUPT_CONTROL>());

impl WhpInterruptControl {
    fn from_message(msg: InterruptMessage) -> Self {
        let ty = match msg.delivery_mode {
            InterruptDeliveryMode::Fixed => 0_u64,
            InterruptDeliveryMode::LowestPriority => 1_u64,
            InterruptDeliveryMode::Nmi => 4_u64,
        };
        let dest_mode = match msg.destination_mode {
            InterruptDestinationMode::Physical => 0_u64,
            InterruptDestinationMode::Logical => 1_u64,
        };
        let trigger_mode = match msg.trigger_mode {
            InterruptTriggerMode::Edge => 0_u64,
            InterruptTriggerMode::Level => 1_u64,
        };
        Self {
            control: (ty & 0xFF) | ((dest_mode & 0x0F) << 8) | ((trigger_mode & 0x0F) << 12),
            destination: msg.destination,
            vector: u32::from(msg.vector),
        }
    }
}

type FnWHvRequestInterrupt = unsafe extern "system" fn(
    Hypervisor::WHV_PARTITION_HANDLE,
    *const WhpInterruptControl,
    u32,
) -> HRESULT;

macro_rules! whp_status_context {
    ($op:literal, $code:expr) => {
        match $code {
            ERROR_MOD_NOT_FOUND_CODE => concat!("ERROR_MOD_NOT_FOUND in ", $op),
            ERROR_PROC_NOT_FOUND_CODE => concat!("ERROR_PROC_NOT_FOUND in ", $op),
            HR_E_ACCESSDENIED_CODE => concat!("E_ACCESSDENIED in ", $op),
            HR_E_OUTOFMEMORY_CODE => concat!("E_OUTOFMEMORY in ", $op),
            HR_E_INVALIDARG_CODE => concat!("E_INVALIDARG in ", $op),
            HR_WHV_E_UNKNOWN_CAPABILITY_CODE => concat!("WHV_E_UNKNOWN_CAPABILITY in ", $op),
            HR_WHV_E_INSUFFICIENT_BUFFER_CODE => concat!("WHV_E_INSUFFICIENT_BUFFER in ", $op),
            HR_WHV_E_UNKNOWN_PROPERTY_CODE => concat!("WHV_E_UNKNOWN_PROPERTY in ", $op),
            HR_WHV_E_UNSUPPORTED_CAPABILITY_CODE => {
                concat!("WHV_E_UNSUPPORTED_CAPABILITY in ", $op)
            }
            HR_WHV_E_PARTITION_PROPERTY_INVALID_CODE => {
                concat!("WHV_E_PARTITION_PROPERTY_INVALID in ", $op)
            }
            HR_WHV_E_GPA_RANGE_NOT_FOUND_CODE => concat!("WHV_E_GPA_RANGE_NOT_FOUND in ", $op),
            HR_WHV_E_VP_ALREADY_EXISTS_CODE => concat!("WHV_E_VP_ALREADY_EXISTS in ", $op),
            HR_WHV_E_VP_DOES_NOT_EXIST_CODE => concat!("WHV_E_VP_DOES_NOT_EXIST in ", $op),
            HR_WHV_E_INVALID_VP_STATE_CODE => concat!("WHV_E_INVALID_VP_STATE in ", $op),
            HR_WHV_E_INVALID_VP_REGISTER_NAME_CODE => {
                concat!("WHV_E_INVALID_VP_REGISTER_NAME in ", $op)
            }
            HR_WHV_E_UNSUPPORTED_PROCESSOR_CONFIG_CODE => {
                concat!("WHV_E_UNSUPPORTED_PROCESSOR_CONFIG in ", $op)
            }
            HR_ERROR_VID_PARTITION_ALREADY_EXISTS_CODE => {
                concat!("ERROR_VID_PARTITION_ALREADY_EXISTS in ", $op)
            }
            HR_ERROR_VID_PARTITION_DOES_NOT_EXIST_CODE => {
                concat!("ERROR_VID_PARTITION_DOES_NOT_EXIST in ", $op)
            }
            HR_ERROR_VID_PARTITION_NAME_NOT_FOUND_CODE => {
                concat!("ERROR_VID_PARTITION_NAME_NOT_FOUND in ", $op)
            }
            _ => concat!("HRESULT/WIN32 in ", $op),
        }
    };
}

macro_rules! whp_backend_err {
    ($op:literal, $code:expr) => {{
        let code: i32 = $code;
        HvError::BackendFailure {
            code,
            context: whp_status_context!($op, code),
        }
    }};
}

fn last_win32_error_i32() -> i32 {
    // SAFETY: `GetLastError` reads the calling thread's Win32 last-error slot cleanly.
    let err = unsafe { Foundation::GetLastError() };
    i32::try_from(err).unwrap_or(-1)
}

#[derive(Debug)]
struct WinHvModule(Foundation::HMODULE);

// SAFETY: The handle is a process-wide module token. It is only passed to `GetProcAddress` and
// `FreeLibrary`, which may be called from any thread.
unsafe impl Send for WinHvModule {}
// SAFETY: The handle is never mutated through a shared reference, so sharing it is sound.
unsafe impl Sync for WinHvModule {}

impl WinHvModule {
    fn load() -> HvResult<Self> {
        let wide_name: Vec<u16> = "WinHvPlatform.dll\0".encode_utf16().collect();
        // SAFETY: `wide_name` is a NUL-terminated UTF-16 DLL filename buffer.
        let handle = unsafe { LibraryLoader::LoadLibraryW(wide_name.as_ptr()) };
        if handle.is_null() {
            let code = last_win32_error_i32();
            return Err(whp_backend_err!("LoadLibraryW(WinHvPlatform.dll)", code));
        }
        Ok(Self(handle))
    }

    fn raw(&self) -> Foundation::HMODULE {
        self.0
    }
}

impl Drop for WinHvModule {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `self.0` was returned by `LoadLibraryW` and is owned solely by `WinHvModule`.
            unsafe {
                Foundation::FreeLibrary(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

macro_rules! load_whp_proc {
    ($module:expr, $sym:expr, $ty:ty, $op:literal) => {{
        // SAFETY: `$module` is a live `WinHvPlatform.dll` handle and `$sym` is NUL-terminated ASCII.
        let proc_opt = unsafe { LibraryLoader::GetProcAddress($module, $sym.as_ptr()) };
        let Some(raw_fn) = proc_opt else {
            let code = last_win32_error_i32();
            return Err(whp_backend_err!($op, code));
        };
        // SAFETY: `WinHvPlatform.dll` exports `$sym` with the exact `extern "system"` ABI of `$ty`.
        unsafe { transmute::<unsafe extern "system" fn() -> isize, $ty>(raw_fn) }
    }};
}

#[derive(Debug)]
struct WhpApi {
    _module: WinHvModule,
    get_capability: FnWHvGetCapability,
    create_partition: FnWHvCreatePartition,
    set_partition_property: FnWHvSetPartitionProperty,
    setup_partition: FnWHvSetupPartition,
    delete_partition: FnWHvDeletePartition,
    map_gpa_range: FnWHvMapGpaRange,
    unmap_gpa_range: FnWHvUnmapGpaRange,
    create_vp: FnWHvCreateVirtualProcessor,
    delete_vp: FnWHvDeleteVirtualProcessor,
    run_vp: FnWHvRunVirtualProcessor,
    get_vp_registers: FnWHvGetVirtualProcessorRegisters,
    set_vp_registers: FnWHvSetVirtualProcessorRegisters,
    request_interrupt: FnWHvRequestInterrupt,
}

impl WhpApi {
    fn load() -> HvResult<Arc<Self>> {
        let module = WinHvModule::load()?;
        let raw = module.raw();
        Ok(Arc::new(Self {
            get_capability: load_whp_proc!(
                raw,
                b"WHvGetCapability\0",
                FnWHvGetCapability,
                "GetProcAddress(WHvGetCapability)"
            ),
            create_partition: load_whp_proc!(
                raw,
                b"WHvCreatePartition\0",
                FnWHvCreatePartition,
                "GetProcAddress(WHvCreatePartition)"
            ),
            set_partition_property: load_whp_proc!(
                raw,
                b"WHvSetPartitionProperty\0",
                FnWHvSetPartitionProperty,
                "GetProcAddress(WHvSetPartitionProperty)"
            ),
            setup_partition: load_whp_proc!(
                raw,
                b"WHvSetupPartition\0",
                FnWHvSetupPartition,
                "GetProcAddress(WHvSetupPartition)"
            ),
            delete_partition: load_whp_proc!(
                raw,
                b"WHvDeletePartition\0",
                FnWHvDeletePartition,
                "GetProcAddress(WHvDeletePartition)"
            ),
            map_gpa_range: load_whp_proc!(
                raw,
                b"WHvMapGpaRange\0",
                FnWHvMapGpaRange,
                "GetProcAddress(WHvMapGpaRange)"
            ),
            unmap_gpa_range: load_whp_proc!(
                raw,
                b"WHvUnmapGpaRange\0",
                FnWHvUnmapGpaRange,
                "GetProcAddress(WHvUnmapGpaRange)"
            ),
            create_vp: load_whp_proc!(
                raw,
                b"WHvCreateVirtualProcessor\0",
                FnWHvCreateVirtualProcessor,
                "GetProcAddress(WHvCreateVirtualProcessor)"
            ),
            delete_vp: load_whp_proc!(
                raw,
                b"WHvDeleteVirtualProcessor\0",
                FnWHvDeleteVirtualProcessor,
                "GetProcAddress(WHvDeleteVirtualProcessor)"
            ),
            run_vp: load_whp_proc!(
                raw,
                b"WHvRunVirtualProcessor\0",
                FnWHvRunVirtualProcessor,
                "GetProcAddress(WHvRunVirtualProcessor)"
            ),
            get_vp_registers: load_whp_proc!(
                raw,
                b"WHvGetVirtualProcessorRegisters\0",
                FnWHvGetVirtualProcessorRegisters,
                "GetProcAddress(WHvGetVirtualProcessorRegisters)"
            ),
            set_vp_registers: load_whp_proc!(
                raw,
                b"WHvSetVirtualProcessorRegisters\0",
                FnWHvSetVirtualProcessorRegisters,
                "GetProcAddress(WHvSetVirtualProcessorRegisters)"
            ),
            request_interrupt: load_whp_proc!(
                raw,
                b"WHvRequestInterrupt\0",
                FnWHvRequestInterrupt,
                "GetProcAddress(WHvRequestInterrupt)"
            ),
            _module: module,
        }))
    }

    fn hypervisor_present(&self) -> HvResult<bool> {
        // SAFETY: `WHV_CAPABILITY` is a plain-old-data union cleanly zero-initialized on the stack.
        let mut cap: Hypervisor::WHV_CAPABILITY = unsafe { zeroed() };
        let mut written: u32 = 0;
        let buf_size = u32::try_from(size_of::<Hypervisor::WHV_CAPABILITY>()).unwrap_or(u32::MAX);
        // SAFETY: `cap` and `written` are writable stack outputs of `WHV_CAPABILITY` size.
        let hr = unsafe {
            (self.get_capability)(
                Hypervisor::WHvCapabilityCodeHypervisorPresent,
                ptr::from_mut(&mut cap).cast::<c_void>(),
                buf_size,
                &mut written,
            )
        };
        if hr < 0 {
            return Err(whp_backend_err!(
                "WHvGetCapability(WHvCapabilityCodeHypervisorPresent)",
                hr
            ));
        }
        // SAFETY: When `WHvCapabilityCodeHypervisorPresent` succeeds, `cap.HypervisorPresent`
        // holds the returned `BOOL`.
        let present: Foundation::BOOL = unsafe { cap.HypervisorPresent };
        Ok(present != 0)
    }
}

const GP_REG_NAMES: [Hypervisor::WHV_REGISTER_NAME; GP_REG_COUNT] = [
    Hypervisor::WHvX64RegisterRax,
    Hypervisor::WHvX64RegisterRbx,
    Hypervisor::WHvX64RegisterRcx,
    Hypervisor::WHvX64RegisterRdx,
    Hypervisor::WHvX64RegisterRsi,
    Hypervisor::WHvX64RegisterRdi,
    Hypervisor::WHvX64RegisterRsp,
    Hypervisor::WHvX64RegisterRbp,
    Hypervisor::WHvX64RegisterR8,
    Hypervisor::WHvX64RegisterR9,
    Hypervisor::WHvX64RegisterR10,
    Hypervisor::WHvX64RegisterR11,
    Hypervisor::WHvX64RegisterR12,
    Hypervisor::WHvX64RegisterR13,
    Hypervisor::WHvX64RegisterR14,
    Hypervisor::WHvX64RegisterR15,
    Hypervisor::WHvX64RegisterRip,
    Hypervisor::WHvX64RegisterRflags,
];

// Architectural order so CR3/CR4.PAE/EFER/CR0 and GDTR/IDTR precede CS..LDTR.
const SREG_NAMES: [Hypervisor::WHV_REGISTER_NAME; SREG_COUNT] = [
    Hypervisor::WHvX64RegisterGdtr,
    Hypervisor::WHvX64RegisterIdtr,
    Hypervisor::WHvX64RegisterCr2,
    Hypervisor::WHvX64RegisterCr3,
    Hypervisor::WHvX64RegisterCr4,
    Hypervisor::WHvX64RegisterCr8,
    Hypervisor::WHvX64RegisterEfer,
    Hypervisor::WHvX64RegisterCr0,
    Hypervisor::WHvX64RegisterCs,
    Hypervisor::WHvX64RegisterDs,
    Hypervisor::WHvX64RegisterEs,
    Hypervisor::WHvX64RegisterFs,
    Hypervisor::WHvX64RegisterGs,
    Hypervisor::WHvX64RegisterSs,
    Hypervisor::WHvX64RegisterTr,
    Hypervisor::WHvX64RegisterLdtr,
];

fn pack_segment_attributes(seg: &SegmentReg) -> u16 {
    u16::from(seg.type_ & 0x0F)
        | (u16::from(seg.s) << 4)
        | (u16::from(seg.dpl & 0x03) << 5)
        | (u16::from(seg.present) << 7)
        | (u16::from(seg.avl) << 12)
        | (u16::from(seg.l) << 13)
        | (u16::from(seg.db) << 14)
        | (u16::from(seg.g) << 15)
}

fn unpack_segment_attributes(attrs: u16, base: u64, limit: u32, selector: u16) -> SegmentReg {
    SegmentReg {
        base,
        limit,
        selector,
        type_: (attrs & 0x0F) as u8,
        present: (attrs & (1 << 7)) != 0,
        dpl: ((attrs >> 5) & 0x03) as u8,
        db: (attrs & (1 << 14)) != 0,
        s: (attrs & (1 << 4)) != 0,
        l: (attrs & (1 << 13)) != 0,
        g: (attrs & (1 << 15)) != 0,
        avl: (attrs & (1 << 12)) != 0,
    }
}

fn segment_to_whp(seg: &SegmentReg) -> Hypervisor::WHV_X64_SEGMENT_REGISTER {
    Hypervisor::WHV_X64_SEGMENT_REGISTER {
        Base: seg.base,
        Limit: seg.limit,
        Selector: seg.selector,
        Anonymous: Hypervisor::WHV_X64_SEGMENT_REGISTER_0 {
            Attributes: pack_segment_attributes(seg),
        },
    }
}

fn segment_from_whp(raw: Hypervisor::WHV_X64_SEGMENT_REGISTER) -> SegmentReg {
    // SAFETY: `Attributes` reads the raw 16-bit architectural descriptor attributes word.
    let attrs = unsafe { raw.Anonymous.Attributes };
    unpack_segment_attributes(attrs, raw.Base, raw.Limit, raw.Selector)
}

fn dtable_to_whp(dt: &DescriptorTable) -> Hypervisor::WHV_X64_TABLE_REGISTER {
    Hypervisor::WHV_X64_TABLE_REGISTER {
        Pad: [0; 3],
        Limit: dt.limit,
        Base: dt.base,
    }
}

fn dtable_from_whp(raw: Hypervisor::WHV_X64_TABLE_REGISTER) -> DescriptorTable {
    DescriptorTable {
        base: raw.Base,
        limit: raw.Limit,
    }
}

fn reg64_value(v: u64) -> Hypervisor::WHV_REGISTER_VALUE {
    Hypervisor::WHV_REGISTER_VALUE { Reg64: v }
}

fn segment_value(seg: &SegmentReg) -> Hypervisor::WHV_REGISTER_VALUE {
    Hypervisor::WHV_REGISTER_VALUE {
        Segment: segment_to_whp(seg),
    }
}

fn table_value(dt: &DescriptorTable) -> Hypervisor::WHV_REGISTER_VALUE {
    Hypervisor::WHV_REGISTER_VALUE {
        Table: dtable_to_whp(dt),
    }
}

/// Length in bytes of the instruction that caused a VM exit.
///
/// `WHV_VP_EXIT_CONTEXT.InstructionLength` is the low 4 bits of the byte that follows the 16-bit
/// `ExecutionState` field (byte offset 2). The `InstructionByteCount` field inside the per-exit
/// contexts is only the number of pre-fetched instruction bytes, so it must not be used to
/// advance RIP.
fn exit_instruction_length(vp: &Hypervisor::WHV_VP_EXIT_CONTEXT) -> u64 {
    // SAFETY: `WHV_VP_EXIT_CONTEXT` is a `repr(C)` struct of 40 bytes, so reading byte 2 stays in
    // bounds of the referenced value.
    let byte = unsafe { ptr::from_ref(vp).cast::<u8>().add(2).read() };
    u64::from(byte & 0x0F)
}

/// Windows Hypervisor Platform backend (`WinHvPlatform.dll`).
///
/// `unsafe` FFI is permitted only inside this module and [`crate::kvm`].
#[derive(Debug)]
pub struct WhpHypervisor {
    api: Arc<WhpApi>,
}

impl WhpHypervisor {
    /// Dynamically loads `WinHvPlatform.dll` and queries `WHvCapabilityCodeHypervisorPresent`.
    ///
    /// Returns `Ok(true)` when WHP is present and ready, `Ok(false)` when the capability query
    /// succeeds but reports hypervisor unavailable, or `Err(HvError::BackendFailure)` with the
    /// failing Win32/`HRESULT` call name and code.
    pub fn probe_hypervisor_present() -> HvResult<bool> {
        let api = WhpApi::load()?;
        api.hypervisor_present()
    }

    /// Loads `WinHvPlatform.dll` and verifies `WHvGetCapability(WHvCapabilityCodeHypervisorPresent)`.
    pub fn open() -> HvResult<Self> {
        let api = WhpApi::load()?;
        if !api.hypervisor_present()? {
            return Err(HvError::BackendFailure {
                code: 0,
                context: "WHvCapabilityCodeHypervisorPresent=false in WHvGetCapability",
            });
        }
        Ok(Self { api })
    }
}

impl HvTrait for WhpHypervisor {
    type Vm = WhpVm;

    fn name(&self) -> &'static str {
        "whp"
    }

    fn create_vm_with_config(&self, config: VmConfig) -> HvResult<Self::Vm> {
        let mut partition: Hypervisor::WHV_PARTITION_HANDLE = NULL_PARTITION;
        let create_hr = {
            let _lifecycle = whp_lifecycle_lock();
            // SAFETY: `partition` is writable stack storage receiving the new WHP partition handle.
            unsafe { (self.api.create_partition)(&mut partition) }
        };
        if create_hr < 0 {
            return Err(whp_backend_err!("WHvCreatePartition", create_hr));
        }

        let inner = WhpPartitionInner {
            api: Arc::clone(&self.api),
            partition,
            lapic_enabled: config.enable_lapic,
            slots: BTreeMap::new(),
            vcpu_ids: BTreeSet::new(),
        };

        // SAFETY: `WHV_PARTITION_PROPERTY` is a POD union safely initialized via `zeroed()`.
        let mut proc_prop: Hypervisor::WHV_PARTITION_PROPERTY = unsafe { zeroed() };
        proc_prop.ProcessorCount = 1;
        let prop_size =
            u32::try_from(size_of::<Hypervisor::WHV_PARTITION_PROPERTY>()).unwrap_or(u32::MAX);
        let prop_hr = {
            let _lifecycle = whp_lifecycle_lock();
            // SAFETY: `inner.partition` is a newly created WHP partition and `proc_prop` is valid.
            unsafe {
                (inner.api.set_partition_property)(
                    inner.partition,
                    Hypervisor::WHvPartitionPropertyCodeProcessorCount,
                    ptr::from_ref(&proc_prop).cast::<c_void>(),
                    prop_size,
                )
            }
        };
        if prop_hr < 0 {
            return Err(whp_backend_err!(
                "WHvSetPartitionProperty(ProcessorCount)",
                prop_hr
            ));
        }

        if config.enable_lapic {
            // SAFETY: `WHV_PARTITION_PROPERTY` is a POD union safely initialized via `zeroed()`.
            let mut apic_prop: Hypervisor::WHV_PARTITION_PROPERTY = unsafe { zeroed() };
            apic_prop.LocalApicEmulationMode = Hypervisor::WHvX64LocalApicEmulationModeXApic;
            let apic_hr = {
                let _lifecycle = whp_lifecycle_lock();
                // SAFETY: `LocalApicEmulationMode` must be set prior to `WHvSetupPartition`.
                unsafe {
                    (inner.api.set_partition_property)(
                        inner.partition,
                        Hypervisor::WHvPartitionPropertyCodeLocalApicEmulationMode,
                        ptr::from_ref(&apic_prop).cast::<c_void>(),
                        prop_size,
                    )
                }
            };
            if apic_hr < 0 {
                return Err(whp_backend_err!(
                    "WHvSetPartitionProperty(LocalApicEmulationMode)",
                    apic_hr
                ));
            }
        }

        let setup_hr = {
            let _lifecycle = whp_lifecycle_lock();
            // SAFETY: Partition properties were set on `inner.partition`; `WHvSetupPartition` finalizes it.
            unsafe { (inner.api.setup_partition)(inner.partition) }
        };
        if setup_hr < 0 {
            return Err(whp_backend_err!("WHvSetupPartition", setup_hr));
        }

        Ok(WhpVm {
            inner: Arc::new(Mutex::new(inner)),
        })
    }
}

#[derive(Debug)]
struct MappedWhpSlot {
    region: MemoryRegion,
    _backing: HostMemory,
}

#[derive(Debug)]
struct WhpPartitionInner {
    api: Arc<WhpApi>,
    partition: Hypervisor::WHV_PARTITION_HANDLE,
    lapic_enabled: bool,
    slots: BTreeMap<u32, MappedWhpSlot>,
    vcpu_ids: BTreeSet<u32>,
}

impl Drop for WhpPartitionInner {
    fn drop(&mut self) {
        if self.partition != NULL_PARTITION {
            let _lifecycle = whp_lifecycle_lock();
            for &vp_id in &self.vcpu_ids {
                // SAFETY: `self.partition` is still open and `vp_id` has not yet been deleted.
                let _ = unsafe { (self.api.delete_vp)(self.partition, vp_id) };
            }
            for mapped in self.slots.values() {
                if let Ok(size_u64) = u64::try_from(mapped.region.size) {
                    // SAFETY: `self.partition` is still open and this slot was previously mapped.
                    let _ = unsafe {
                        (self.api.unmap_gpa_range)(
                            self.partition,
                            mapped.region.guest_addr,
                            size_u64,
                        )
                    };
                }
            }
            // SAFETY: All vCPUs and mapped slots were torn down above; `self.partition` is non-null.
            unsafe {
                (self.api.delete_partition)(self.partition);
            }
            self.partition = NULL_PARTITION;
        }
        self.vcpu_ids.clear();
        self.slots.clear();
    }
}

/// Windows Hypervisor Platform virtual machine partition.
#[derive(Debug)]
pub struct WhpVm {
    inner: Arc<Mutex<WhpPartitionInner>>,
}

#[derive(Debug, Clone)]
struct WhpInterruptInjector {
    inner: Arc<Mutex<WhpPartitionInner>>,
}

fn send_whp_interrupt(inner: &Mutex<WhpPartitionInner>, msg: InterruptMessage) -> HvResult<()> {
    let (api, partition) = {
        let guard = inner.lock().unwrap_or_else(|e| e.into_inner());
        if !guard.lapic_enabled {
            return Err(HvError::BackendFailure {
                code: HR_E_INVALIDARG_CODE,
                context: "inject_interrupt requires VmConfig::with_lapic()",
            });
        }
        (Arc::clone(&guard.api), guard.partition)
    };
    if partition == NULL_PARTITION {
        return Err(HvError::BackendFailure {
            code: HR_ERROR_VID_PARTITION_DOES_NOT_EXIST_CODE,
            context: "NULL partition in WHvRequestInterrupt",
        });
    }
    let ctrl = WhpInterruptControl::from_message(msg);
    let ctrl_size = u32::try_from(size_of::<WhpInterruptControl>()).unwrap_or(0);
    // SAFETY: `partition` is configured in XApic mode, stays live while `inner` Arc is held, and
    // `ctrl` matches `WHV_INTERRUPT_CONTROL`. Releasing `inner` lock first avoids blocking on `run_vp`.
    let hr = unsafe { (api.request_interrupt)(partition, &ctrl, ctrl_size) };
    if hr < 0 {
        return Err(whp_backend_err!("WHvRequestInterrupt", hr));
    }
    Ok(())
}

impl InterruptInjector for WhpInterruptInjector {
    fn inject_interrupt(&self, msg: InterruptMessage) -> HvResult<()> {
        send_whp_interrupt(&self.inner, msg)
    }
}

impl VirtualMachine for WhpVm {
    type Vcpu = WhpVcpu;

    fn map_memory(
        &mut self,
        slot: u32,
        guest_addr: u64,
        backing: HostMemory,
        perms: MemoryPermissions,
    ) -> HvResult<()> {
        if !guest_addr.is_multiple_of(PAGE_SIZE as u64) {
            return Err(HvError::InvalidMemoryMapping(
                "guest_addr must be 4096-byte page aligned for WHP",
            ));
        }
        let size = backing.len();
        if size == 0 || !size.is_multiple_of(PAGE_SIZE) {
            return Err(HvError::InvalidMemoryMapping(
                "WHP memory size must be a non-zero multiple of 4096 bytes",
            ));
        }
        let userspace_addr = backing.as_whp_userspace_addr();
        if !userspace_addr.is_multiple_of(PAGE_SIZE) {
            return Err(HvError::InvalidMemoryMapping(
                "host backing pointer must be 4096-byte aligned for WHP",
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
        validate_whp_lapic_gpa_range(guard.lapic_enabled, guest_addr, size)?;

        let mut flags: Hypervisor::WHV_MAP_GPA_RANGE_FLAGS = 0;
        if perms.read {
            flags |= Hypervisor::WHvMapGpaRangeFlagRead;
        }
        if perms.write {
            flags |= Hypervisor::WHvMapGpaRangeFlagWrite;
        }
        if perms.execute {
            flags |= Hypervisor::WHvMapGpaRangeFlagExecute;
        }

        let source_ptr = userspace_addr as *const c_void;
        let hr = {
            let _lifecycle = whp_lifecycle_lock();
            // SAFETY: `guard.partition` is configured, `source_ptr` is page-aligned host RAM of length
            // `size_u64`, and `_backing` stays retained inside `guard.slots` until unmap or drop.
            unsafe {
                (guard.api.map_gpa_range)(guard.partition, source_ptr, guest_addr, size_u64, flags)
            }
        };
        if hr < 0 {
            return Err(whp_backend_err!("WHvMapGpaRange", hr));
        }

        guard.slots.insert(
            slot,
            MappedWhpSlot {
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
        let size_u64 = u64::try_from(existing.region.size)
            .map_err(|_| HvError::InvalidMemoryMapping("memory size overflows u64"))?;
        let guest_addr = existing.region.guest_addr;

        let hr = {
            let _lifecycle = whp_lifecycle_lock();
            // SAFETY: `guard.partition` is configured and `[guest_addr..guest_addr+size_u64]` is mapped.
            unsafe { (guard.api.unmap_gpa_range)(guard.partition, guest_addr, size_u64) }
        };
        if hr < 0 {
            return Err(whp_backend_err!("WHvUnmapGpaRange", hr));
        }

        guard.slots.remove(&slot);
        Ok(())
    }

    fn create_vcpu(&mut self, id: u32) -> HvResult<Self::Vcpu> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.vcpu_ids.contains(&id) {
            return Err(HvError::VcpuAlreadyExists(id));
        }

        let hr = {
            let _lifecycle = whp_lifecycle_lock();
            // SAFETY: `guard.partition` is finalized via `WHvSetupPartition` and `id` is unique.
            unsafe { (guard.api.create_vp)(guard.partition, id, 0) }
        };
        if hr < 0 {
            return Err(whp_backend_err!("WHvCreateVirtualProcessor", hr));
        }

        guard.vcpu_ids.insert(id);
        Ok(WhpVcpu {
            id,
            pending_mmio_read: None,
            inner: Arc::clone(&self.inner),
        })
    }

    fn inject_interrupt(&mut self, msg: InterruptMessage) -> HvResult<()> {
        send_whp_interrupt(&self.inner, msg)
    }

    fn interrupt_injector(&self) -> Arc<dyn InterruptInjector> {
        Arc::new(WhpInterruptInjector {
            inner: Arc::clone(&self.inner),
        })
    }
}

/// Windows Hypervisor Platform virtual processor handle.
#[derive(Debug)]
pub struct WhpVcpu {
    id: u32,
    pending_mmio_read: Option<(GpReg, bool, u8)>,
    inner: Arc<Mutex<WhpPartitionInner>>,
}

impl Drop for WhpVcpu {
    fn drop(&mut self) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.partition != NULL_PARTITION && guard.vcpu_ids.remove(&self.id) {
            let _lifecycle = whp_lifecycle_lock();
            // SAFETY: `guard.partition` is live and `self.id` was tracked in `guard.vcpu_ids`.
            unsafe {
                (guard.api.delete_vp)(guard.partition, self.id);
            }
        }
    }
}

impl WhpVcpu {
    fn advance_rip(&self, next_rip: u64) -> HvResult<()> {
        let reg_name = Hypervisor::WHvX64RegisterRip;
        let reg_val = reg64_value(next_rip);
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: `guard.partition` and vCPU `self.id` are active and point to stack registers.
        let hr = unsafe {
            (guard.api.set_vp_registers)(guard.partition, self.id, &reg_name, 1, &reg_val)
        };
        if hr < 0 {
            return Err(whp_backend_err!("WHvSetVirtualProcessorRegisters(Rip)", hr));
        }
        Ok(())
    }
}

impl Vcpu for WhpVcpu {
    fn id(&self) -> u32 {
        self.id
    }

    fn run(&mut self) -> HvResult<VmExit> {
        self.pending_mmio_read = None;

        // SAFETY: `WHV_RUN_VP_EXIT_CONTEXT` is a plain-old-data output struct for WHP.
        let mut exit_ctx: Hypervisor::WHV_RUN_VP_EXIT_CONTEXT = unsafe { zeroed() };
        let ctx_size =
            u32::try_from(size_of::<Hypervisor::WHV_RUN_VP_EXIT_CONTEXT>()).unwrap_or(u32::MAX);

        let (api, partition) = {
            let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (Arc::clone(&guard.api), guard.partition)
        };
        if partition == NULL_PARTITION {
            return Err(HvError::BackendFailure {
                code: HR_ERROR_VID_PARTITION_DOES_NOT_EXIST_CODE,
                context: "NULL partition in WHvRunVirtualProcessor",
            });
        }
        // SAFETY: `partition` and vCPU `self.id` stay open via `self.inner`, `exit_ctx` fits
        // `ctx_size`, and dropping the partition lock beforehand prevents deadlocking async interrupts.
        let hr = unsafe {
            (api.run_vp)(
                partition,
                self.id,
                ptr::from_mut(&mut exit_ctx).cast::<c_void>(),
                ctx_size,
            )
        };
        if hr < 0 {
            return Err(whp_backend_err!("WHvRunVirtualProcessor", hr));
        }

        match exit_ctx.ExitReason {
            Hypervisor::WHvRunVpExitReasonX64IoPortAccess => {
                // SAFETY: `ExitReason == WHvRunVpExitReasonX64IoPortAccess` activates `IoPortAccess`.
                let io_ctx = unsafe { exit_ctx.Anonymous.IoPortAccess };
                let insn_len = exit_instruction_length(&exit_ctx.VpContext);
                if insn_len == 0 {
                    return Err(HvError::BackendFailure {
                        code: -1,
                        context: "zero VpContext.InstructionLength in WHvRunVirtualProcessor",
                    });
                }
                // SAFETY: `AccessInfo.AsUINT32` exposes the packed 32-bit I/O access bitfields.
                let access_raw = unsafe { io_ctx.AccessInfo.AsUINT32 };
                let is_write = (access_raw & 1) != 0;
                let size_raw = ((access_raw >> 1) & 0x7) as u8;
                let size = match size_raw {
                    1 | 2 | 4 => size_raw,
                    _ => {
                        return Err(HvError::BackendFailure {
                            code: i32::from(size_raw),
                            context: "unsupported IoPort AccessSize in WHvRunVirtualProcessor",
                        });
                    }
                };

                let next_rip = exit_ctx.VpContext.Rip.wrapping_add(insn_len);
                self.advance_rip(next_rip)?;

                if is_write {
                    let masked = match size {
                        1 => (io_ctx.Rax as u32) & 0xFF,
                        2 => (io_ctx.Rax as u32) & 0xFFFF,
                        _ => io_ctx.Rax as u32,
                    };
                    Ok(VmExit::Pio {
                        direction: IoDirection::Out,
                        port: io_ctx.PortNumber,
                        size,
                        value: masked,
                    })
                } else {
                    Ok(VmExit::Pio {
                        direction: IoDirection::In,
                        port: io_ctx.PortNumber,
                        size,
                        value: 0,
                    })
                }
            }
            Hypervisor::WHvRunVpExitReasonMemoryAccess => {
                // SAFETY: `ExitReason == WHvRunVpExitReasonMemoryAccess` activates `MemoryAccess`.
                let mem_ctx = unsafe { exit_ctx.Anonymous.MemoryAccess };
                // SAFETY: `AccessInfo.AsUINT32` holds `AccessType` in bits 0..2 (`1` = write).
                let access_raw = unsafe { mem_ctx.AccessInfo.AsUINT32 };
                let access_is_write = (access_raw & 0x3) == 1;
                let count = usize::from(mem_ctx.InstructionByteCount.min(16));
                let insn_bytes = &mem_ctx.InstructionBytes[..count];
                let cs = segment_from_whp(exit_ctx.VpContext.Cs);
                let gp_regs = self.get_regs()?;
                let decoded = decode_mmio_mov(insn_bytes, cs.l, cs.db, &gp_regs)?;

                let decoded_len = match decoded {
                    MmioDecodedOp::Write { insn_len, .. }
                    | MmioDecodedOp::Read { insn_len, .. } => u64::from(insn_len),
                };
                let vp_len = exit_instruction_length(&exit_ctx.VpContext);
                let insn_len = if vp_len > 0 { vp_len } else { decoded_len };
                if insn_len == 0 {
                    return Err(HvError::BackendFailure {
                        code: -1,
                        context: "zero instruction length in WHP MemoryAccess",
                    });
                }
                let next_rip = exit_ctx.VpContext.Rip.wrapping_add(insn_len);
                self.advance_rip(next_rip)?;

                match decoded {
                    MmioDecodedOp::Write { value, size, .. } => {
                        if !access_is_write {
                            return Err(HvError::BackendFailure {
                                code: -1,
                                context: "WHP MemoryAccess direction mismatch on MMIO write",
                            });
                        }
                        Ok(VmExit::Mmio {
                            is_write: true,
                            addr: mem_ctx.Gpa,
                            size,
                            value,
                        })
                    }
                    MmioDecodedOp::Read {
                        dest,
                        high_byte,
                        size,
                        ..
                    } => {
                        if access_is_write {
                            return Err(HvError::BackendFailure {
                                code: -1,
                                context: "WHP MemoryAccess direction mismatch on MMIO read",
                            });
                        }
                        self.pending_mmio_read = Some((dest, high_byte, size));
                        Ok(VmExit::Mmio {
                            is_write: false,
                            addr: mem_ctx.Gpa,
                            size,
                            value: 0,
                        })
                    }
                }
            }
            Hypervisor::WHvRunVpExitReasonX64Halt => {
                let insn_len = exit_instruction_length(&exit_ctx.VpContext);
                if insn_len > 0 {
                    let next_rip = exit_ctx.VpContext.Rip.wrapping_add(insn_len);
                    self.advance_rip(next_rip)?;
                }
                Ok(VmExit::Hlt)
            }
            Hypervisor::WHvRunVpExitReasonX64ApicEoi => {
                // SAFETY: `ExitReason == WHvRunVpExitReasonX64ApicEoi` activates `ApicEoi`.
                let eoi = unsafe { exit_ctx.Anonymous.ApicEoi };
                Ok(VmExit::IoapicEoi {
                    vector: (eoi.InterruptVector & 0xFF) as u8,
                })
            }
            Hypervisor::WHvRunVpExitReasonUnrecoverableException => Ok(VmExit::Shutdown),
            other => Ok(VmExit::Unhandled {
                reason: u32::try_from(other).unwrap_or(u32::MAX),
                detail: "untranslated WHvRunVirtualProcessor exit reason",
            }),
        }
    }

    fn complete_mmio_read(&mut self, value: u64) -> HvResult<()> {
        let Some((dest, high_byte, size)) = self.pending_mmio_read.take() else {
            return Err(HvError::BackendFailure {
                code: HR_E_INVALIDARG_CODE,
                context: "complete_mmio_read called without pending WHP MMIO read",
            });
        };
        let mut regs = self.get_regs()?;
        apply_mmio_read_to_regs(&mut regs, dest, high_byte, size, value)?;
        self.set_regs(&regs)
    }

    fn get_regs(&self) -> HvResult<StandardRegs> {
        // SAFETY: `WHV_REGISTER_VALUE` is a plain-old-data union safely zeroed on the stack.
        let mut values: [Hypervisor::WHV_REGISTER_VALUE; GP_REG_COUNT] = unsafe { zeroed() };
        let count = u32::try_from(GP_REG_COUNT).unwrap_or(0);

        let hr = {
            let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            // SAFETY: `guard.partition` and vCPU `self.id` are open; arrays have `GP_REG_COUNT` items.
            unsafe {
                (guard.api.get_vp_registers)(
                    guard.partition,
                    self.id,
                    GP_REG_NAMES.as_ptr(),
                    count,
                    values.as_mut_ptr(),
                )
            }
        };
        if hr < 0 {
            return Err(whp_backend_err!(
                "WHvGetVirtualProcessorRegisters(StandardRegs)",
                hr
            ));
        }

        // SAFETY: Each requested register name returns a 64-bit integer in `Reg64`.
        unsafe {
            Ok(StandardRegs {
                rax: values[0].Reg64,
                rbx: values[1].Reg64,
                rcx: values[2].Reg64,
                rdx: values[3].Reg64,
                rsi: values[4].Reg64,
                rdi: values[5].Reg64,
                rsp: values[6].Reg64,
                rbp: values[7].Reg64,
                r8: values[8].Reg64,
                r9: values[9].Reg64,
                r10: values[10].Reg64,
                r11: values[11].Reg64,
                r12: values[12].Reg64,
                r13: values[13].Reg64,
                r14: values[14].Reg64,
                r15: values[15].Reg64,
                rip: values[16].Reg64,
                rflags: values[17].Reg64,
            })
        }
    }

    fn set_regs(&mut self, regs: &StandardRegs) -> HvResult<()> {
        self.pending_mmio_read = None;
        let values = [
            reg64_value(regs.rax),
            reg64_value(regs.rbx),
            reg64_value(regs.rcx),
            reg64_value(regs.rdx),
            reg64_value(regs.rsi),
            reg64_value(regs.rdi),
            reg64_value(regs.rsp),
            reg64_value(regs.rbp),
            reg64_value(regs.r8),
            reg64_value(regs.r9),
            reg64_value(regs.r10),
            reg64_value(regs.r11),
            reg64_value(regs.r12),
            reg64_value(regs.r13),
            reg64_value(regs.r14),
            reg64_value(regs.r15),
            reg64_value(regs.rip),
            reg64_value(regs.rflags),
        ];
        let count = u32::try_from(GP_REG_COUNT).unwrap_or(0);

        let hr = {
            let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            // SAFETY: `guard.partition` and vCPU `self.id` are open; arrays have `GP_REG_COUNT` items.
            unsafe {
                (guard.api.set_vp_registers)(
                    guard.partition,
                    self.id,
                    GP_REG_NAMES.as_ptr(),
                    count,
                    values.as_ptr(),
                )
            }
        };
        if hr < 0 {
            return Err(whp_backend_err!(
                "WHvSetVirtualProcessorRegisters(StandardRegs)",
                hr
            ));
        }
        Ok(())
    }

    fn get_sregs(&self) -> HvResult<SpecialRegs> {
        // SAFETY: `WHV_REGISTER_VALUE` is a plain-old-data union safely zeroed on the stack.
        let mut values: [Hypervisor::WHV_REGISTER_VALUE; SREG_COUNT] = unsafe { zeroed() };
        let count = u32::try_from(SREG_COUNT).unwrap_or(0);

        let hr = {
            let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            // SAFETY: `guard.partition` and vCPU `self.id` are open; arrays have `SREG_COUNT` items.
            unsafe {
                (guard.api.get_vp_registers)(
                    guard.partition,
                    self.id,
                    SREG_NAMES.as_ptr(),
                    count,
                    values.as_mut_ptr(),
                )
            }
        };
        if hr < 0 {
            return Err(whp_backend_err!(
                "WHvGetVirtualProcessorRegisters(SpecialRegs)",
                hr
            ));
        }

        // SAFETY: Indices `0..2` hold `Table`, `2..8` hold `Reg64`, and `8..16` hold `Segment`
        // matching `SREG_NAMES`.
        unsafe {
            Ok(SpecialRegs {
                gdt: dtable_from_whp(values[0].Table),
                idt: dtable_from_whp(values[1].Table),
                cr2: values[2].Reg64,
                cr3: values[3].Reg64,
                cr4: values[4].Reg64,
                cr8: values[5].Reg64,
                efer: values[6].Reg64,
                cr0: values[7].Reg64,
                cs: segment_from_whp(values[8].Segment),
                ds: segment_from_whp(values[9].Segment),
                es: segment_from_whp(values[10].Segment),
                fs: segment_from_whp(values[11].Segment),
                gs: segment_from_whp(values[12].Segment),
                ss: segment_from_whp(values[13].Segment),
                tr: segment_from_whp(values[14].Segment),
                ldt: segment_from_whp(values[15].Segment),
            })
        }
    }

    fn set_sregs(&mut self, sregs: &SpecialRegs) -> HvResult<()> {
        let values = [
            table_value(&sregs.gdt),
            table_value(&sregs.idt),
            reg64_value(sregs.cr2),
            reg64_value(sregs.cr3),
            reg64_value(sregs.cr4),
            reg64_value(sregs.cr8),
            reg64_value(sregs.efer),
            reg64_value(sregs.cr0),
            segment_value(&sregs.cs),
            segment_value(&sregs.ds),
            segment_value(&sregs.es),
            segment_value(&sregs.fs),
            segment_value(&sregs.gs),
            segment_value(&sregs.ss),
            segment_value(&sregs.tr),
            segment_value(&sregs.ldt),
        ];
        let count = u32::try_from(SREG_COUNT).unwrap_or(0);

        let hr = {
            let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            // SAFETY: `guard.partition` and vCPU `self.id` are open; arrays have `SREG_COUNT` items.
            unsafe {
                (guard.api.set_vp_registers)(
                    guard.partition,
                    self.id,
                    SREG_NAMES.as_ptr(),
                    count,
                    values.as_ptr(),
                )
            }
        };
        if hr < 0 {
            return Err(whp_backend_err!(
                "WHvSetVirtualProcessorRegisters(SpecialRegs)",
                hr
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_attributes_round_trip() {
        let seg = SegmentReg {
            base: 0x0000_1000,
            limit: 0xFFFF,
            selector: 0x08,
            type_: 0x0B,
            present: true,
            dpl: 0,
            db: false,
            s: true,
            l: false,
            g: false,
            avl: false,
        };
        let whp_seg = segment_to_whp(&seg);
        let decoded = segment_from_whp(whp_seg);
        assert_eq!(decoded, seg);
    }

    #[test]
    fn backend_failure_includes_call_name_and_code() {
        let mod_err = whp_backend_err!("LoadLibraryW(WinHvPlatform.dll)", 126);
        assert_eq!(
            mod_err,
            HvError::BackendFailure {
                code: 126,
                context: "ERROR_MOD_NOT_FOUND in LoadLibraryW(WinHvPlatform.dll)",
            }
        );
        assert!(format!("{mod_err}").contains("0x0000007E"));

        let access_err = whp_backend_err!("WHvCreatePartition", HR_E_ACCESSDENIED_CODE);
        assert_eq!(
            access_err,
            HvError::BackendFailure {
                code: HR_E_ACCESSDENIED_CODE,
                context: "E_ACCESSDENIED in WHvCreatePartition",
            }
        );
        assert!(format!("{access_err}").contains("0x80070005"));
        assert!(format!("{access_err:?}").contains("0x80070005"));

        let vid_err =
            whp_backend_err!("WHvMapGpaRange", HR_ERROR_VID_PARTITION_ALREADY_EXISTS_CODE);
        assert_eq!(
            vid_err,
            HvError::BackendFailure {
                code: HR_ERROR_VID_PARTITION_ALREADY_EXISTS_CODE,
                context: "ERROR_VID_PARTITION_ALREADY_EXISTS in WHvMapGpaRange",
            }
        );
        assert!(format!("{vid_err}").contains("0xC0370008"));
        assert!(format!("{vid_err:?}").contains("0xC0370008"));
    }

    #[test]
    fn lapic_gpa_validation_rejects_apic_page_when_enabled() {
        assert_eq!(validate_whp_lapic_gpa_range(true, 0x0000, 0x9000), Ok(()));
        assert_eq!(
            validate_whp_lapic_gpa_range(true, 0xFEC0_0000, 0x1000),
            Ok(())
        );
        assert_eq!(
            validate_whp_lapic_gpa_range(false, 0xFEE0_0000, 0x1000),
            Ok(())
        );
        assert_eq!(
            validate_whp_lapic_gpa_range(true, 0xFEE0_0000, 0x1000),
            Err(HvError::InvalidMemoryMapping(
                "WHP GPA range overlaps reserved local APIC page 0xFEE00000..0xFEE01000",
            ))
        );
        assert_eq!(
            validate_whp_lapic_gpa_range(true, 0xFEDF_F000, 0x2000),
            Err(HvError::InvalidMemoryMapping(
                "WHP GPA range overlaps reserved local APIC page 0xFEE00000..0xFEE01000",
            ))
        );
    }

    #[test]
    fn lapic_partition_maps_ram_at_zero_and_rejects_apic_page_mapping() {
        let require_hv = std::env::var("ROMI_REQUIRE_HV").as_deref() == Ok("1");
        match WhpHypervisor::probe_hypervisor_present() {
            Ok(true) => {}
            Ok(false) => {
                let reason = "WHvGetCapability(WHvCapabilityCodeHypervisorPresent) reported false";
                if require_hv {
                    panic!("ROMI_REQUIRE_HV=1 set, but WHP is unavailable: {reason}");
                }
                eprintln!("SKIPPED: WHP not available on windows-2025 runner ({reason})");
                return;
            }
            Err(err) => {
                if require_hv {
                    panic!("ROMI_REQUIRE_HV=1 set, but WHP is unavailable: {err}");
                }
                eprintln!("SKIPPED: WHP not available on windows-2025 runner ({err})");
                return;
            }
        }

        let hv = WhpHypervisor::open().expect("open WHP backend");
        let mut vm = hv
            .create_vm_with_config(VmConfig::with_lapic())
            .expect("create WHP partition with LAPIC emulation");

        let ram_page = HostMemory::new_zeroed(PAGE_SIZE).expect("allocate 4 KiB RAM page");
        assert_eq!(
            vm.map_memory(0, 0x0000, ram_page, MemoryPermissions::READ_WRITE_EXEC),
            Ok(())
        );

        let apic_page = HostMemory::new_zeroed(PAGE_SIZE).expect("allocate 4 KiB APIC test page");
        let apic_res = vm.map_memory(
            1,
            WHP_LAPIC_MMIO_BASE,
            apic_page,
            MemoryPermissions::READ_WRITE,
        );
        assert_eq!(
            apic_res,
            Err(HvError::InvalidMemoryMapping(
                "WHP GPA range overlaps reserved local APIC page 0xFEE00000..0xFEE01000",
            ))
        );
    }

    #[test]
    fn interrupt_control_encoding_matches_whp_abi() {
        let msg = InterruptMessage::edge_fixed(0x24, 3);
        let ctrl = WhpInterruptControl::from_message(msg);
        assert_eq!(ctrl.control, 0);
        assert_eq!(ctrl.destination, 3);
        assert_eq!(ctrl.vector, 0x24);

        let logical = InterruptMessage {
            vector: 0x31,
            destination: 0x05,
            destination_mode: InterruptDestinationMode::Logical,
            delivery_mode: InterruptDeliveryMode::LowestPriority,
            trigger_mode: InterruptTriggerMode::Edge,
            level_assert: true,
        };
        let lctrl = WhpInterruptControl::from_message(logical);
        assert_eq!(lctrl.control, 0x0101);
        assert_eq!(lctrl.destination, 5);
        assert_eq!(lctrl.vector, 0x31);
    }
}
