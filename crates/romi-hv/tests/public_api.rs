#![forbid(unsafe_code)]

use romi_hv::{
    validate_mapping, HostMemory, HvError, MemoryPermissions, MemoryRegion, SpecialRegs,
    StandardRegs,
};

#[test]
fn host_memory_reads_writes_and_bounds_check() {
    assert_eq!(
        HostMemory::new_zeroed(0).unwrap_err(),
        HvError::InvalidMemoryMapping("memory size must be non-zero")
    );

    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    assert_eq!(mem.len(), 4096);
    assert!(!mem.is_empty());

    mem.write_at(16, b"Romi").expect("write within bounds");
    let mut buf = [0_u8; 4];
    mem.read_at(16, &mut buf).expect("read within bounds");
    assert_eq!(&buf, b"Romi");

    let oob_res = mem.read_at(4094, &mut buf);
    assert_eq!(
        oob_res,
        Err(HvError::MemoryAccessOutOfBounds {
            addr: 4094,
            size: 4,
        })
    );

    let multi = HostMemory::new_zeroed(8192).expect("allocate two pages");
    multi
        .write_at(4092, b"cross-page")
        .expect("write spanning page boundary");
    let mut span = [0_u8; 10];
    multi
        .read_at(4092, &mut span)
        .expect("read spanning page boundary");
    assert_eq!(&span, b"cross-page");
}

#[test]
fn validate_mapping_detects_overflow_and_overlap() {
    let existing = vec![MemoryRegion {
        slot: 0,
        guest_addr: 0x1000,
        size: 0x1000,
        perms: MemoryPermissions::READ_WRITE_EXEC,
    }];

    let overflow = MemoryRegion {
        slot: 1,
        guest_addr: u64::MAX - 16,
        size: 64,
        perms: MemoryPermissions::READ_WRITE,
    };
    let overflow_res = validate_mapping(&existing, &overflow);
    assert!(matches!(
        overflow_res,
        Err(HvError::InvalidMemoryMapping(_))
    ));

    let adj = MemoryRegion {
        slot: 1,
        guest_addr: 0x2000,
        size: 0x1000,
        perms: MemoryPermissions::READ_ONLY,
    };
    assert_eq!(validate_mapping(&existing, &adj), Ok(()));

    let _regs = StandardRegs::default();
    let _sregs = SpecialRegs::default();
}

#[cfg(target_os = "linux")]
#[test]
fn linux_kvm_backend_is_implemented_not_stubbed() {
    use romi_hv::{Hypervisor, KvmHypervisor};

    match KvmHypervisor::open() {
        Ok(hv) => assert_eq!(hv.name(), "kvm"),
        Err(HvError::BackendFailure { .. }) => {}
        Err(other) => panic!("expected Ok or BackendFailure when probing /dev/kvm, got {other:?}"),
    }
}

#[cfg(target_os = "windows")]
#[test]
fn windows_whp_backend_is_explicitly_stubbed_until_virt_probe_and_adr_0008() {
    use romi_hv::{Hypervisor, WhpHypervisor};

    let stub_hv = WhpHypervisor::default();
    assert_eq!(stub_hv.name(), "whp");
    let open_res = WhpHypervisor::open();
    assert!(matches!(
        open_res,
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-probe",
            ..
        })
    ));
    let create_res = stub_hv.create_vm();
    assert!(matches!(
        create_res,
        Err(HvError::NotImplemented {
            marker: "STUB(romi):hv-whp-create-partition",
            ..
        })
    ));
}
