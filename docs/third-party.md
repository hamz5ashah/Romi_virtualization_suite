# Third-Party Dependency Policy (`docs/third-party.md`)

Romi's own source code and products are **proprietary** (Copyright (c) 2026 Syed Hamza Ali Shah; all rights reserved; see `LICENSE`; not open source). All core components (VMM, device models, `.rvd` disk format and storage engine, user-mode virtual switch and TCP/IP stack, ACPI/SMBIOS generators, snapshot engine, guest agents, Qt GUI, installers, and updater) are written in-house.

## Pre-Approved Exceptions

| Component | Usage | License | Linking / Integration | Distribution |
| --- | --- | --- | --- | --- |
| Qt 6 (`Widgets`, `Gui`, `Core`, `Network`) | Cross-platform native desktop GUI | `LGPLv3` modules only | Dynamically linked | Ships in Romi products |
| EDK II (`OVMF`) | UEFI firmware with Secure Boot | `BSD-2-Clause-Patent` | Built from audited source | Ships in Romi products |
| TPM 2.0 Reference Code | Virtual TPM 2.0 (`vTPM`) | `BSD-3-Clause` | Isolated per-VM state | Ships in Romi products |
| Audited Cryptography | AES-256-XTS, Argon2id, BLAKE3 | `MIT` / `Apache-2.0` / `CC0-1.0` | Pinned & vendored | Ships in Romi products |
| `zstd` | `.rvd` cluster compression | `BSD-3-Clause` | Pinned & vendored | Ships in Romi products |
| Rust `std` + audited crate allow-list | Core VMM, daemon, CLI, agent | `MIT` / `Apache-2.0` / `BSD` | Enforced by `cargo-deny` & `cargo-audit` | Ships in Romi products |
| `libc` (`0.2`, `ADR-0008` Option K1) | Linux KVM `ioctl`/`open`/`mmap` backend (`crates/romi-hv`, `cfg(target_os = "linux")`; interim `Option K3` inline FFI active pending `K1` switch) | `MIT OR Apache-2.0` | `cfg(target_os = "linux")` only; pinned via `Cargo.lock` once enabled | Ships in Romi products (Linux builds once enabled) |
| `windows-sys` (`0.59`, `Win32_Foundation`, `Win32_System_Hypervisor`, `Win32_System_LibraryLoader`) | Windows WHP backend (`crates/romi-hv`, `cfg(target_os = "windows")`, `ADR-0008` Option W1) | `MIT OR Apache-2.0` | Pinned via `Cargo.lock`; runtime-loaded `WinHvPlatform.dll` | Ships in Romi products (Windows builds) |
| OS & Kernel APIs | KVM, WHP, `io_uring`, IOCP, WASAPI, PipeWire | Host OS-provided | Direct FFI / syscalls | Host OS interface (not shipped by Romi) |
| Linux guest kernel & external test initramfs (`ADR-0010`) | Automated CI guest boot tests (`ROMI_TEST_KERNEL`, `ROMI_TEST_INITRAMFS`) | `GPL-2.0-only` (kernel) / `0BSD` (optional Toybox if used) | External unlinked CI test inputs only; never embedded (`include_bytes!`) or linked | CI-only (never distributed with Romi) |

The Linux kernel and any GPL initramfs content are external CI test inputs, never distributed with Romi; if Romi ever ships a kernel or guest image, `GPL-2.0` obligations apply to that component and require separate review.

Any dependency outside this table requires an ADR with a license and security review. GPL or AGPL dependencies require explicit written approval from Syed Hamza Ali Shah.
CI enforces `publish = false` on unpublished proprietary workspace crates (`[licenses.private] ignore = true` in `tools/deny.toml`), pinned vendoring, third-party license checking via `cargo-deny`, `cargo-audit`, and CycloneDX SBOM generation.
