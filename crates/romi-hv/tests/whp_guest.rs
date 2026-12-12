#![forbid(unsafe_code)]

#[cfg(target_os = "windows")]
#[test]
fn whp_real_mode_guest_prints_ok_and_halts() {
    use romi_hv::{conformance::assert_real_mode_com1_ok_and_hlt, Hypervisor, WhpHypervisor};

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
    assert_eq!(hv.name(), "whp");

    let serial_out = assert_real_mode_com1_ok_and_hlt(&hv);
    assert_eq!(serial_out, b"OK\n");
    let out = String::from_utf8_lossy(&serial_out);
    eprintln!("\nGUEST OUTPUT: {out:?}");
}
