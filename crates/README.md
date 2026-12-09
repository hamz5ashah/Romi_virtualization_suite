# `crates/` — Romi Rust Workspace

Status:
- `M0-08` (`crates/romi-hv` core): **Done (tested)** — CI run #5 (`25b3d49`, `ubuntu-24.04` + `windows-2025`). The `#[cfg(test)]` in-memory mock is **not** a hypervisor backend.
- `M0-09` (Linux KVM guest): **Done (tested)** — CI run `48307294230` (`ubuntu-24.04`: `test kvm_real_mode_guest_prints_ok_and_halts ... ok`).
- `M0-10` (Windows WHP guest): **In progress** — Implemented in `crates/romi-hv/src/whp.rs` (`windows-sys`, `ADR-0008` Option W1) with `tests/whp_guest.rs`; becomes **Done** only when a CI log shows the WHP guest test actually ran and passed on `windows-2025`.

## Structure of `crates/romi-hv`

- `crates/romi-hv/src/lib.rs` — `#![deny(unsafe_code)]` root exporting safe core types + OS modules `kvm` (`#[cfg(target_os = "linux")]`) and `whp` (`#[cfg(target_os = "windows")]`).
- `crates/romi-hv/src/traits.rs`, `memory.rs`, `regs.rs`, `error.rs`, `conformance.rs` — All enforce `#![forbid(unsafe_code)]`.
- `crates/romi-hv/src/mock.rs` — Strict `#[cfg(test)]` test-only in-memory mock (`#![forbid(unsafe_code)]`); NOT a production hypervisor backend.
- `crates/romi-hv/src/kvm.rs` — Linux KVM backend (`M0-09` Done).
- `crates/romi-hv/src/whp.rs` — Windows WHP backend (`windows-sys` under `[target.'cfg(target_os = "windows")'.dependencies]`, runtime `WinHvPlatform.dll` loader, `M0-10` In progress).

## Open `STUB(romi)` Functions

Zero open `STUB(romi)` items remain in `crates/romi-hv`. Only `STUB(romi):qt6-shell` (`ui/README.md`) remains open, held at the `M0-06` wireframe approval gate.

## CI / Native Commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
cargo test --workspace
```

