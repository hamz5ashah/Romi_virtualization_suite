# Third-Party Dependency Policy (`docs/third-party.md`)

All core components (VMM, device models, `.rvd` disk format and storage engine, user-mode virtual switch and TCP/IP stack, ACPI/SMBIOS generators, snapshot engine, guest agents, Qt GUI, installers, and updater) are written in-house.

## Pre-Approved Exceptions

| Component | Usage | License Policy | Linking / Integration |
| --- | --- | --- | --- |
| Qt 6 (Widgets, Gui, Core, Network) | Cross-platform native desktop GUI | LGPLv3 modules only | Dynamically linked |
| EDK II (OVMF) | UEFI firmware with Secure Boot | BSD-2-Clause-Patent | Built from audited source |
| TPM 2.0 Reference Implementation | Virtual TPM 2.0 (`vTPM`) | BSD-3-Clause | Isolated per-VM state |
| Audited Cryptography | AES-256-XTS, Argon2id, BLAKE3 | MIT / Apache-2.0 / CC0 | Pinned & vendored |
| zstd | `.rvd` cluster compression | BSD-3-Clause | Pinned & vendored |
| Rust std + audited crate allow-list | Core VMM, daemon, CLI, agent | MIT / Apache-2.0 / BSD | Enforced by `cargo-deny` & `cargo-audit` |
| `libc` (`0.2`, `ADR-0008` Option K1) | Linux KVM `ioctl`/`open`/`mmap` backend (`crates/romi-hv`, `cfg(target_os = "linux")`; interim `Option K3` inline FFI active pending `K1` switch) | MIT OR Apache-2.0 | `cfg(target_os = "linux")` only; pinned via `Cargo.lock` once enabled |
| `windows-sys` (`0.59`, `Win32_Foundation`, `Win32_System_Hypervisor`, `Win32_System_LibraryLoader`) | Windows WHP backend (`crates/romi-hv`, `cfg(target_os = "windows")`, `ADR-0008` Option W1) | MIT OR Apache-2.0 | Pinned via `Cargo.lock`; runtime-loaded `WinHvPlatform.dll` |
| OS & Kernel APIs | KVM, WHP, `io_uring`, IOCP, WASAPI, PipeWire | OS-provided | Direct FFI / syscalls |

Any dependency outside this table requires an ADR with a license and security review. GPL or AGPL dependencies require explicit written approval from Syed Hamza Ali Shah.
CI enforces pinned vendoring, `cargo-deny`, `cargo-audit`, and CycloneDX SBOM generation.
