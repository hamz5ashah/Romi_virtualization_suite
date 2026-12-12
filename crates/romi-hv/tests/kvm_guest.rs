#![forbid(unsafe_code)]

#[cfg(target_os = "linux")]
#[ignore = "requires /dev/kvm hardware virtualization"]
#[test]
fn kvm_real_mode_guest_prints_ok_and_halts() {
    use romi_hv::{conformance::assert_real_mode_com1_ok_and_hlt, Hypervisor, KvmHypervisor};

    let hv = KvmHypervisor::open().expect("open /dev/kvm");
    assert_eq!(hv.name(), "kvm");

    let serial_out = assert_real_mode_com1_ok_and_hlt(&hv);
    assert_eq!(serial_out, b"OK\n");
    let out = String::from_utf8_lossy(&serial_out);
    eprintln!("\nGUEST OUTPUT: {out:?}");
}

#[cfg(target_os = "linux")]
#[ignore = "requires /dev/kvm hardware virtualization"]
#[test]
fn kvm_passes_shared_conformance_suite() {
    use romi_hv::{conformance::run_conformance_suite, KvmHypervisor};

    let hv = KvmHypervisor::open().expect("open /dev/kvm");
    run_conformance_suite(&hv);
}
