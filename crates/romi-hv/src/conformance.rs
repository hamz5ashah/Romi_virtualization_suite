#![forbid(unsafe_code)]

use crate::error::HvError;
use crate::memory::{HostMemory, MemoryPermissions};
use crate::regs::{check_sregs_kernel_rules, DescriptorTable, SpecialRegs, StandardRegs};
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
    assert_long_mode_com1_pio_and_hlt(hv);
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

/// Boots a 64-bit long-mode guest (identity-mapped 2 MiB pages for 1 GiB, GDT, `COM1` `"OK64\n"` + `HLT`).
pub fn assert_long_mode_com1_pio_and_hlt<H: Hypervisor>(hv: &H) -> Vec<u8> {
    const PML4_ADDR: u64 = 0x1000;
    const PDPT_ADDR: u64 = 0x2000;
    const PD_ADDR: u64 = 0x3000;
    const GDT_ADDR: u64 = 0x4000;
    const STUB_ADDR: u64 = 0x4100;
    const STACK_TOP: u64 = 0x6000;

    const PTE_PRESENT_RW: u64 = 0x03;
    const PDE_PRESENT_RW_2M: u64 = 0x83;

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(6 * 4096).expect("allocate 24 KiB guest RAM");

    // PML4[0] -> PDPT, PDPT[0] -> PD, PD[0..512] -> 512 x 2 MiB identity pages (1 GiB).
    mem.write_at(
        PML4_ADDR as usize,
        &(PDPT_ADDR | PTE_PRESENT_RW).to_le_bytes(),
    )
    .expect("write PML4[0]");
    mem.write_at(
        PDPT_ADDR as usize,
        &(PD_ADDR | PTE_PRESENT_RW).to_le_bytes(),
    )
    .expect("write PDPT[0]");
    for i in 0..512_u64 {
        let pde = (i << 21) | PDE_PRESENT_RW_2M;
        mem.write_at(PD_ADDR as usize + (i as usize) * 8, &pde.to_le_bytes())
            .expect("write PD entry");
    }

    // GDT: 0x00 null, 0x08 64-bit code (L=1, DB=0, G=1, P=1, type=0xB), 0x10 data (type=0x3).
    let gdt_entries: [u64; 3] = [
        0x0000_0000_0000_0000,
        0x00AF_9B00_0000_FFFF,
        0x00CF_9300_0000_FFFF,
    ];
    for (idx, entry) in gdt_entries.iter().enumerate() {
        mem.write_at(GDT_ADDR as usize + idx * 8, &entry.to_le_bytes())
            .expect("write GDT entry");
    }

    #[rustfmt::skip]
    let stub: &[u8] = &[
        0xBA, 0xF8, 0x03, 0x00, 0x00, // mov edx, 0x03F8 (COM1)
        0xB0, b'O',                   // mov al, 'O'
        0xEE,                         // out dx, al
        0xB0, b'K',                   // mov al, 'K'
        0xEE,                         // out dx, al
        0xB0, b'6',                   // mov al, '6'
        0xEE,                         // out dx, al
        0xB0, b'4',                   // mov al, '4'
        0xEE,                         // out dx, al
        0xB0, b'\n',                  // mov al, '\n'
        0xEE,                         // out dx, al
        0xF4,                         // hlt
    ];
    mem.write_at(STUB_ADDR as usize, stub)
        .expect("write 64-bit code stub");

    vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC)
        .expect("map long-mode guest RAM");

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    let init_sregs = vcpu.get_sregs().expect("get initial sregs");
    let sregs = configure_long_mode_sregs(init_sregs, PML4_ADDR, GDT_ADDR);
    assert_eq!(check_sregs_kernel_rules(&sregs), Ok(()));

    vcpu.set_sregs(&sregs).expect("set 64-bit long-mode sregs");

    let init_regs = StandardRegs {
        rip: STUB_ADDR,
        rsp: STACK_TOP,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&init_regs)
        .expect("set 64-bit long-mode regs");

    let mut serial_out = Vec::new();
    let mut halted = false;
    for _ in 0..32 {
        match vcpu.run().expect("run 64-bit long-mode vcpu") {
            VmExit::Pio {
                direction: IoDirection::Out,
                port: COM1_DATA,
                size: 1,
                value,
            } => {
                serial_out.push((value & 0xFF) as u8);
            }
            VmExit::Hlt => {
                halted = true;
                break;
            }
            other => panic!("unexpected VM exit during 64-bit long-mode test: {other:?}"),
        }
    }

    assert!(halted, "64-bit guest must stop on VmExit::Hlt");
    assert_eq!(serial_out, b"OK64\n");
    serial_out
}

/// Applies the 64-bit long-mode control registers, GDT, and segment selectors used by the test.
pub fn configure_long_mode_sregs(
    mut sregs: SpecialRegs,
    pml4_addr: u64,
    gdt_addr: u64,
) -> SpecialRegs {
    const CR0_PE: u64 = 1 << 0;
    const CR0_PG: u64 = 1 << 31;
    const CR4_PAE: u64 = 1 << 5;
    const EFER_LME: u64 = 1 << 8;
    const EFER_LMA: u64 = 1 << 10;

    sregs.cr3 = pml4_addr;
    sregs.cr4 |= CR4_PAE;
    sregs.efer |= EFER_LME | EFER_LMA;
    sregs.cr0 |= CR0_PE | CR0_PG;
    sregs.gdt = DescriptorTable {
        base: gdt_addr,
        limit: 23,
    };

    sregs.cs.base = 0;
    sregs.cs.limit = 0xFFFF_FFFF;
    sregs.cs.selector = 0x08;
    sregs.cs.type_ = 0x0B;
    sregs.cs.present = true;
    sregs.cs.dpl = 0;
    sregs.cs.db = false;
    sregs.cs.s = true;
    sregs.cs.l = true;
    sregs.cs.g = true;
    sregs.cs.avl = false;

    for data_seg in [
        &mut sregs.ds,
        &mut sregs.es,
        &mut sregs.fs,
        &mut sregs.gs,
        &mut sregs.ss,
    ] {
        data_seg.base = 0;
        data_seg.limit = 0xFFFF_FFFF;
        data_seg.selector = 0x10;
        data_seg.type_ = 0x03;
        data_seg.present = true;
        data_seg.dpl = 0;
        data_seg.db = true;
        data_seg.s = true;
        data_seg.l = false;
        data_seg.g = true;
        data_seg.avl = false;
    }

    sregs.tr.base = 0;
    sregs.tr.limit = 0xFFFF;
    sregs.tr.selector = 0;
    sregs.tr.type_ = 0x0B;
    sregs.tr.present = true;
    sregs.tr.dpl = 0;
    sregs.tr.db = false;
    sregs.tr.s = false;
    sregs.tr.l = false;
    sregs.tr.g = false;
    sregs.tr.avl = false;

    sregs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_mode_conformance_sregs_satisfies_kvm_kernel_rules() {
        let initial = SpecialRegs {
            cr0: 0x6000_0010,
            ..SpecialRegs::default()
        };
        let sregs = configure_long_mode_sregs(initial, 0x1000, 0x4000);
        assert_eq!(check_sregs_kernel_rules(&sregs), Ok(()));
    }
}
