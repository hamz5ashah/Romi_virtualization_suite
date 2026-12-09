#![forbid(unsafe_code)]

use crate::error::HvError;
use crate::memory::{HostMemory, MemoryPermissions};
use crate::regs::StandardRegs;
use crate::traits::{Hypervisor, IoDirection, Vcpu, VirtualMachine, VmExit};

const COM1_DATA: u16 = 0x03F8;
const COM1_LSR: u16 = 0x03FD;

fn configure_real_mode_sregs(vcpu: &mut impl Vcpu) {
    let mut sregs = vcpu.get_sregs().expect("get initial sregs");
    for seg in [
        &mut sregs.cs,
        &mut sregs.ds,
        &mut sregs.es,
        &mut sregs.fs,
        &mut sregs.gs,
        &mut sregs.ss,
    ] {
        seg.base = 0;
        seg.limit = 0xFFFF;
        seg.selector = 0;
        seg.present = true;
        seg.dpl = 0;
        seg.db = false;
        seg.s = true;
        seg.l = false;
        seg.g = false;
        seg.avl = false;
    }
    sregs.cs.type_ = 0x0B;
    sregs.ds.type_ = 0x03;
    sregs.es.type_ = 0x03;
    sregs.fs.type_ = 0x03;
    sregs.gs.type_ = 0x03;
    sregs.ss.type_ = 0x03;
    vcpu.set_sregs(&sregs).expect("set sregs");
}

/// Runs the shared `romi-hv` conformance suite against any [`Hypervisor`] implementation.
pub fn run_conformance_suite<H: Hypervisor>(hv: &H) {
    assert_memory_map_unmap_and_validation(hv);
    assert_register_round_trip(hv);
    assert_serial_com1_pio_and_hlt(hv);
    assert_mmio_and_pio_in_exits(hv);
}

/// Verifies guest physical memory mapping, overlap/slot validation, unmapping, and remapping.
pub fn assert_memory_map_unmap_and_validation<H: Hypervisor>(hv: &H) {
    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem_a = HostMemory::new_zeroed(4096).expect("allocate 4 KiB page");
    let mem_b = HostMemory::new_zeroed(4096).expect("allocate second 4 KiB page");

    let map0 = vm.map_memory(0, 0x1000, mem_a, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(map0, Ok(()));

    let dup = vm.map_memory(0, 0x8000, mem_b.clone(), MemoryPermissions::READ_WRITE);
    assert_eq!(dup, Err(HvError::SlotAlreadyMapped(0)));

    let overlap = vm.map_memory(1, 0x1800, mem_b.clone(), MemoryPermissions::READ_WRITE);
    assert_eq!(
        overlap,
        Err(HvError::MemoryOverlap {
            guest_addr: 0x1800,
            size: 4096,
        })
    );

    assert_eq!(vm.unmap_memory(99), Err(HvError::SlotNotMapped(99)));
    assert_eq!(vm.unmap_memory(0), Ok(()));

    let remap0 = vm.map_memory(0, 0x2000, mem_b, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(remap0, Ok(()));
}

/// Verifies `set_regs`/`get_regs` and `set_sregs`/`get_sregs` round-trips and duplicate vCPU checks.
pub fn assert_register_round_trip<H: Hypervisor>(hv: &H) {
    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    let map0 = vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(map0, Ok(()));

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    assert_eq!(vcpu.id(), 0);
    assert!(matches!(
        vm.create_vcpu(0),
        Err(HvError::VcpuAlreadyExists(0))
    ));

    let expected_regs = StandardRegs {
        rax: 0x1122_3344_5566_7788,
        rbx: 0xDEAD_BEEF,
        rcx: 42,
        rdx: u64::from(COM1_DATA),
        rsp: 0x0F00,
        rip: 0x0100,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&expected_regs)
        .expect("set_regs should succeed");
    assert_eq!(vcpu.get_regs().expect("get_regs"), expected_regs);

    let mut expected_sregs = vcpu.get_sregs().expect("get initial sregs");
    expected_sregs.cr0 |= 0x1;
    expected_sregs.idt.limit = 0x01FF;
    vcpu.set_sregs(&expected_sregs).expect("set_sregs");
    assert_eq!(vcpu.get_sregs().expect("get_sregs"), expected_sregs);
}

/// Boots a minimal 16-bit x86 machine-code payload that prints `"ROMI\n"` to `COM1 (0x3F8)` and halts.
pub fn assert_serial_com1_pio_and_hlt<H: Hypervisor>(hv: &H) {
    #[rustfmt::skip]
    let payload: &[u8] = &[
        0xBA, 0xF8, 0x03, // mov dx, 0x03f8 (COM1)
        0xB0, b'R',       // mov al, 'R'
        0xEE,             // out dx, al
        0xB0, b'O',       // mov al, 'O'
        0xEE,             // out dx, al
        0xB0, b'M',       // mov al, 'M'
        0xEE,             // out dx, al
        0xB0, b'I',       // mov al, 'I'
        0xEE,             // out dx, al
        0xB0, b'\n',      // mov al, '\n'
        0xEE,             // out dx, al
        0xF4,             // hlt
    ];

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    mem.write_at(0, payload).expect("write payload");
    let map0 = vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(map0, Ok(()));

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    configure_real_mode_sregs(&mut vcpu);
    let init_regs = StandardRegs {
        rip: 0x0000,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&init_regs).expect("set initial regs");

    let mut serial_out = Vec::new();
    let mut saw_hlt = false;
    for _ in 0..16 {
        match vcpu.run().expect("vcpu run") {
            VmExit::Pio {
                direction: IoDirection::Out,
                port: COM1_DATA,
                size: 1,
                value,
            } => {
                serial_out.push((value & 0xFF) as u8);
            }
            VmExit::Hlt => {
                saw_hlt = true;
                break;
            }
            other => panic!("unexpected VM exit during COM1 test: {other:?}"),
        }
    }

    assert!(saw_hlt, "guest should terminate with VmExit::Hlt");
    assert_eq!(serial_out, b"ROMI\n");
}

/// Verifies `PIO IN` plus unmapped `MMIO` write and read exits against the trait.
pub fn assert_mmio_and_pio_in_exits<H: Hypervisor>(hv: &H) {
    #[rustfmt::skip]
    let payload: &[u8] = &[
        0xBA, 0xFD, 0x03, // mov dx, 0x03fd (COM1 LSR)
        0xEC,             // in al, dx
        0xBB, 0x00, 0x90, // mov bx, 0x9000 (unmapped MMIO address)
        0x88, 0x07,       // mov byte ptr [bx], al
        0x8A, 0x07,       // mov al, byte ptr [bx]
        0xBA, 0xF8, 0x03, // mov dx, 0x03f8
        0xEE,             // out dx, al
        0xF4,             // hlt
    ];

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    mem.write_at(0, payload).expect("write payload");
    let map0 = vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(map0, Ok(()));

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    configure_real_mode_sregs(&mut vcpu);
    let init_regs = StandardRegs {
        rip: 0x0000,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&init_regs).expect("set initial regs");

    assert_eq!(
        vcpu.run().expect("step 1: in al, dx"),
        VmExit::Pio {
            direction: IoDirection::In,
            port: COM1_LSR,
            size: 1,
            value: 0,
        }
    );
    let mut regs = vcpu.get_regs().expect("get_regs after IN");
    regs.rax = (regs.rax & !0xFF) | 0x60;
    vcpu.set_regs(&regs).expect("inject LSR=0x60");

    assert_eq!(
        vcpu.run().expect("step 2: mmio write"),
        VmExit::Mmio {
            is_write: true,
            addr: 0x9000,
            size: 1,
            value: 0x60,
        }
    );

    assert_eq!(
        vcpu.run().expect("step 3: mmio read"),
        VmExit::Mmio {
            is_write: false,
            addr: 0x9000,
            size: 1,
            value: 0,
        }
    );
    let mut regs = vcpu.get_regs().expect("get_regs after MMIO read");
    regs.rax = (regs.rax & !0xFF) | 0x5A;
    vcpu.set_regs(&regs).expect("inject MMIO read value 0x5A");

    assert_eq!(
        vcpu.run().expect("step 4: echo via COM1 out"),
        VmExit::Pio {
            direction: IoDirection::Out,
            port: COM1_DATA,
            size: 1,
            value: 0x5A,
        }
    );

    assert_eq!(vcpu.run().expect("step 5: hlt"), VmExit::Hlt);
}
