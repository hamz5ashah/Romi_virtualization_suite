#![forbid(unsafe_code)]

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[test]
fn linux_kernel_boots_to_init_and_prints_banner() {
    use std::path::PathBuf;

    use romi_hv::conformance::boot_linux_to_init;

    let require_hv = std::env::var("ROMI_REQUIRE_HV").as_deref() == Ok("1");
    let kernel_var = std::env::var("ROMI_TEST_KERNEL").ok();
    let initrd_var = std::env::var("ROMI_TEST_INITRAMFS").ok();

    let (Some(kernel_str), Some(initrd_str)) = (kernel_var, initrd_var) else {
        if require_hv {
            panic!("ROMI_REQUIRE_HV=1 set, but ROMI_TEST_KERNEL / ROMI_TEST_INITRAMFS are unset");
        }
        eprintln!("SKIPPED: ROMI_TEST_KERNEL / ROMI_TEST_INITRAMFS not set");
        return;
    };

    let kernel_path = PathBuf::from(&kernel_str);
    let initrd_path = PathBuf::from(&initrd_str);
    if !kernel_path.is_file() || !initrd_path.is_file() {
        if require_hv {
            panic!(
                "ROMI_REQUIRE_HV=1 set, but kernel ({}) or initramfs ({}) file is missing",
                kernel_path.display(),
                initrd_path.display()
            );
        }
        eprintln!(
            "SKIPPED: missing local guest kernel ({}) or initramfs ({})",
            kernel_path.display(),
            initrd_path.display()
        );
        return;
    }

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
        boot_linux_to_init(&hv, &kernel_path, &initrd_path)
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
        boot_linux_to_init(&hv, &kernel_path, &initrd_path)
    };

    assert!(
        serial_out
            .windows(b"ROMI INIT OK".len())
            .any(|w| w == b"ROMI INIT OK"),
        "expected ROMI INIT OK in guest serial output"
    );
    eprintln!("\nGUEST OUTPUT: \"ROMI INIT OK\\n\"");
}
