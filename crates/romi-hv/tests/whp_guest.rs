#![forbid(unsafe_code)]

#[cfg(target_os = "windows")]
#[test]
fn whp_real_mode_guest_prints_ok_and_halts() {
    use romi_hv::{
        HostMemory, Hypervisor, IoDirection, MemoryPermissions, StandardRegs, Vcpu, VirtualMachine,
        VmExit, WhpHypervisor,
    };

    const COM1_DATA: u16 = 0x03F8;

    match WhpHypervisor::probe_hypervisor_present() {
        Ok(true) => {}
        Ok(false) => {
            println!(
                "SKIPPED: WHP not available on windows-2025 runner \
                 (WHvGetCapability(WHvCapabilityCodeHypervisorPresent) reported false)"
            );
            return;
        }
        Err(err) => {
            println!("SKIPPED: WHP not available on windows-2025 runner ({err})");
            return;
        }
    }

    #[rustfmt::skip]
    let guest_code: &[u8] = &[
        0xBA, 0xF8, 0x03, // mov dx, 0x03f8 (COM1)
        0xB0, b'O',       // mov al, 'O'
        0xEE,             // out dx, al
        0xB0, b'K',       // mov al, 'K'
        0xEE,             // out dx, al
        0xB0, b'\n',      // mov al, '\n'
        0xEE,             // out dx, al
        0xF4,             // hlt
    ];

    let hv = WhpHypervisor::open().expect("open WHP backend");
    assert_eq!(hv.name(), "whp");

    let mut vm = hv.create_vm().expect("create WHP partition");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page-aligned guest RAM");
    mem.write_at(0, guest_code).expect("load guest code");
    vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC)
        .expect("map guest RAM slot 0");

    let mut vcpu = vm.create_vcpu(0).expect("create vCPU 0");
    let mut sregs = vcpu.get_sregs().expect("read reset sregs");
    for seg in [
        &mut sregs.cs,
        &mut sregs.ds,
        &mut sregs.es,
        &mut sregs.fs,
        &mut sregs.gs,
        &mut sregs.ss,
    ] {
        seg.base = 0;
        seg.selector = 0;
        seg.limit = 0xFFFF;
        seg.present = true;
    }
    vcpu.set_sregs(&sregs).expect("configure 16-bit real mode");

    let regs = StandardRegs {
        rip: 0x0000,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&regs).expect("set initial guest RIP");

    let mut serial_out = Vec::new();
    let mut halted = false;
    for _ in 0..16 {
        match vcpu.run().expect("run WHP vCPU") {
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
            other => panic!("unexpected WHP exit: {other:?}"),
        }
    }

    assert!(halted, "vCPU must stop on VmExit::Hlt");
    assert_eq!(serial_out, b"OK\n");
}
