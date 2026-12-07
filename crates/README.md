# `crates/` — Romi Rust Workspace

Status: **Blocked in this gVisor container** (`M0-08`, `M0-09`, `M0-10`).

Per Charter Rule 2 (*"Never report a feature you did not test"*), Rule 3 (*"Honest scope"*), and owner approval of **Option A**, uncompiled `.rs` files are intentionally not committed from this gVisor browser sandbox because `rustc`, `cargo`, `/dev/kvm`, and Windows Hypervisor Platform (`WinHvPlatform.dll`) are unavailable here.

## Open Stub Markers

- `STUB(romi):hv-kvm-backend` — `M0-09`: KVM backend (`/dev/kvm`) booting the M0 serial-port (`COM1 0x3F8`) conformance payload.
- `STUB(romi):hv-whp-backend` — `M0-10`: WHP backend (`WinHvPlatform.dll`) booting the identical M0 serial-port conformance payload under Windows 10 22H2 / 11 with VBS/Hyper-V/WSL2 enabled.

## Planned Workspace Layout (starts natively in M0-08)

- `crates/romi-hv/` — Unified `Hypervisor` trait (`ADR-0002`), KVM backend, WHP backend, and shared M0 serial-port conformance test suite.
- `crates/romi-vmm/` — Per-VM sandboxed VMM binary (`ADR-0001`).
- `crates/romid/` — Per-user unprivileged daemon (`ADR-0001`, `ADR-0004`).
- `crates/romictl/` — Full-parity CLI binary (`ADR-0001`).
- `crates/romi-devices/` — Safe Rust (`#![forbid(unsafe_code)]`) virtual devices (`M1+`).
- `crates/romi-storage/` — `.rvd` v1 Copy-on-Write disk engine (`ADR-0003`, `M3+`).
- `crates/romi-net/` — User-mode TCP/IP stack & virtual switch (`M2+`).
- `crates/romi-bench/` — Reproducible benchmark harness including ADR-0007 Windows lazy-restore prototype (`M6–M7`).
- `crates/romi-fuzz/` — `cargo-fuzz` targets mapped to `docs/threat-model/v1.md`.

## Native Handoff Commands (Linux / Windows)

```bash
# On a native Linux (/dev/kvm) or Windows 10/11 (WHP) host with rustup:
cargo init --lib crates/romi-hv
cargo test --workspace
cargo deny --manifest-path Cargo.toml --config tools/deny.toml check
cargo audit
```
