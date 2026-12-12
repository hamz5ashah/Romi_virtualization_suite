#![forbid(unsafe_code)]

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[test]
fn uart_thre_irq_wakes_hlt_and_prints_irq() {
    use romi_hv::conformance::assert_uart_thre_irq_wakes_hlt_and_prints_irq;

    let require_hv = std::env::var("ROMI_REQUIRE_HV").as_deref() == Ok("1");

    #[cfg(target_os = "linux")]
    let serial_out = {
        use romi_hv::KvmHypervisor;

        let hv = match KvmHypervisor::open() {
            Ok(hv) => hv,
            Err(err) => {
                if require_hv {
                    panic!("ROMI_REQUIRE_HV=1 set, but KVM is unavailable: {err}");
                }
                eprintln!("SKIPPED: KVM not available on ubuntu-24.04 runner ({err})");
                return;
            }
        };
        assert_uart_thre_irq_wakes_hlt_and_prints_irq(&hv)
    };

    #[cfg(target_os = "windows")]
    let serial_out = {
        use romi_hv::WhpHypervisor;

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
        assert_uart_thre_irq_wakes_hlt_and_prints_irq(&hv)
    };

    assert_eq!(serial_out, b"IRQ\n");
    let out = String::from_utf8_lossy(&serial_out);
    eprintln!("\nGUEST OUTPUT: {out:?}");
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[test]
fn lapic_oneshot_timer_wakes_hlt_and_prints_tick() {
    use romi_hv::conformance::assert_lapic_oneshot_timer_wakes_hlt_and_prints_tick;

    let require_hv = std::env::var("ROMI_REQUIRE_HV").as_deref() == Ok("1");

    #[cfg(target_os = "linux")]
    let serial_out = {
        use romi_hv::KvmHypervisor;

        let hv = match KvmHypervisor::open() {
            Ok(hv) => hv,
            Err(err) => {
                if require_hv {
                    panic!("ROMI_REQUIRE_HV=1 set, but KVM is unavailable: {err}");
                }
                eprintln!("SKIPPED: KVM not available on ubuntu-24.04 runner ({err})");
                return;
            }
        };
        assert_lapic_oneshot_timer_wakes_hlt_and_prints_tick(&hv)
    };

    #[cfg(target_os = "windows")]
    let serial_out = {
        use romi_hv::WhpHypervisor;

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
        assert_lapic_oneshot_timer_wakes_hlt_and_prints_tick(&hv)
    };

    assert_eq!(serial_out, b"TICK\n");
    let out = String::from_utf8_lossy(&serial_out);
    eprintln!("\nGUEST OUTPUT: {out:?}");
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[test]
fn pit_irq0_ticks_without_exits() {
    use romi_hv::conformance::assert_pit_irq0_ticks_without_exits;

    let require_hv = std::env::var("ROMI_REQUIRE_HV").as_deref() == Ok("1");

    #[cfg(target_os = "linux")]
    let serial_out = {
        use romi_hv::KvmHypervisor;

        let hv = match KvmHypervisor::open() {
            Ok(hv) => hv,
            Err(err) => {
                if require_hv {
                    panic!("ROMI_REQUIRE_HV=1 set, but KVM is unavailable: {err}");
                }
                eprintln!("SKIPPED: KVM not available on ubuntu-24.04 runner ({err})");
                return;
            }
        };
        assert_pit_irq0_ticks_without_exits(&hv)
    };

    #[cfg(target_os = "windows")]
    let serial_out = {
        use romi_hv::WhpHypervisor;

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
        assert_pit_irq0_ticks_without_exits(&hv)
    };

    assert_eq!(serial_out, b"PIT\n");
    let out = String::from_utf8_lossy(&serial_out);
    eprintln!("\nGUEST OUTPUT: {out:?}");
}
