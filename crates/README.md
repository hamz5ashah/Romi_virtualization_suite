# `crates/` — Romi Rust Workspace

Status:
- `M0-08` (`crates/romi-hv`): **In progress** — Workspace `Cargo.toml` and `crates/romi-hv` (`Hypervisor` / `VirtualMachine` / `Vcpu` traits, typed `VmExit`s, `#![forbid(unsafe_code)]` outside OS backend modules, test-only in-memory mock, conformance suite, `ADR-0008`) are committed and wired into `.github/workflows/ci.yml` (`ubuntu-24.04` + `windows-2025`), awaiting green CI run + linked run URL.
- `M0-09` (Linux KVM guest): **Blocked** — Awaiting `.github/workflows/virt-probe.yml` results (`/dev/kvm` availability) and owner approval of `ADR-0008`.
- `M0-10` (Windows WHP guest): **Blocked** — Awaiting `.github/workflows/virt-probe.yml` results (`HypervisorPlatform` / `VirtualizationFirmwareEnabled`) and owner approval of `ADR-0008`.

## Implemented in `crates/romi-hv` (`M0-08`)

- `crates/romi-hv/src/lib.rs` — `#![deny(unsafe_code)]` root exporting safe core types + OS modules `kvm` (`#[cfg(target_os = "linux")]`) and `whp` (`#[cfg(target_os = "windows")]`).
- `crates/romi-hv/src/traits.rs`, `memory.rs`, `regs.rs`, `error.rs`, `conformance.rs` — All enforce `#![forbid(unsafe_code)]`.
- `crates/romi-hv/src/mock.rs` — Strict `#[cfg(test)]` test-only in-memory mock (`#![forbid(unsafe_code)]`); NOT a production hypervisor backend and does not satisfy `M0-09` or `M0-10`.
- `crates/romi-hv/src/kvm.rs` & `whp.rs` — Explicit `STUB(romi)` backend stubs with zero external crates added outside `docs/third-party.md`.

## Open `STUB(romi)` Functions (also tracked in `STATUS.md`)

- Linux (`crates/romi-hv/src/kvm.rs`): `STUB(romi):hv-kvm-open`, `STUB(romi):hv-kvm-create-vm`, `STUB(romi):hv-kvm-map-memory`, `STUB(romi):hv-kvm-unmap-memory`, `STUB(romi):hv-kvm-create-vcpu`, `STUB(romi):hv-kvm-vcpu-run`, `STUB(romi):hv-kvm-get-regs`, `STUB(romi):hv-kvm-set-regs`, `STUB(romi):hv-kvm-get-sregs`, `STUB(romi):hv-kvm-set-sregs`.
- Windows (`crates/romi-hv/src/whp.rs`): `STUB(romi):hv-whp-probe`, `STUB(romi):hv-whp-create-partition`, `STUB(romi):hv-whp-map-gpa-range`, `STUB(romi):hv-whp-unmap-gpa-range`, `STUB(romi):hv-whp-create-vp`, `STUB(romi):hv-whp-run-vp`, `STUB(romi):hv-whp-get-regs`, `STUB(romi):hv-whp-set-regs`, `STUB(romi):hv-whp-get-sregs`, `STUB(romi):hv-whp-set-sregs`.

## CI / Native Commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
cargo test --workspace
```
