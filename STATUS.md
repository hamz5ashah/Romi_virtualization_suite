# Romi — Honest Project Status Ledger

**Owner:** Syed Hamza Ali Shah  
**Active Milestone:** `M0` — Foundation, ADRs, Threat Model, Design System, Wireframes, and Hypervisor Harness  
**Build & Test Environment:** Node/Design Studio runs locally; Rust/KVM/WHP builds and tests run via GitHub Actions (`ubuntu-24.04` and `windows-2025`).

---

## Status Definitions

- **Done (tested):** Executable code or generated assets on disk that pass automated tests in their target environment (for Rust/M0-08+, green GitHub Actions CI on both `ubuntu-24.04` and `windows-2025` with a linked run).
- **Written:** Governance, architecture, policy, or threat-model documentation written to disk (documentation is never marked "tested").
- **In progress:** Implementation or workflows exist on disk, awaiting owner approval or a green CI run URL.
- **Blocked:** Cannot execute or verify in CI or locally because required host hardware, kernel interface, or toolchain (such as `/dev/kvm`, Windows WHP, or Qt 6) is absent or disabled.
- **Planned:** Scheduled for a later milestone.

---

## M0 Deliverable Status

| ID | Area | Deliverable | Status | Verified Files / Evidence |
| :--- | :--- | :--- | :--- | :--- |
| `M0-01` | Governance | Verbatim `CHARTER.md`, `STATUS.md`, `FEATURES.md`, `SECURITY.md`, empty `about.toml` | **Written** | `CHARTER.md`, `STATUS.md`, `FEATURES.md`, `SECURITY.md`, `about.toml` (`about.toml` parser unit-tested via `npm test`) |
| `M0-02` | Architecture | M0 ADRs (`ADR-0001` through `ADR-0008`, incl. Windows lazy restore & KVM/WHP FFI strategy) | **Written** | `docs/adr/ADR-0001-process-isolation.md` .. `docs/adr/ADR-0008-kvm-whp-ffi-strategy.md` |
| `M0-03` | Security | Threat Model v1 | **Written** | `docs/threat-model/v1.md` |
| `M0-04` | Brand & Icons | Custom SVG Romi heart mark (4 detailed + 4 simplified small-size `<= 32 px` variants) & 14 single-stroke VM icons | **Done (tested)** | `docs/design/brand/romi-heart-{,small-}{color-light,color-dark,mono-light,mono-dark}.svg`, verified valid SVG with zero emoji glyphs and zero inner vessel lines at 16/24/32 px |
| `M0-05` | Design System | `docs/design/tokens.json` -> generated CSS/TS tokens (`controlBorder >= 3:1`, system fonts only) & Component Inventory | **Done (tested)** | `docs/design/tokens.json`, `docs/design/component-inventory.md`, `tools/design-studio/src/generated/tokens.{css,ts}`; `npm test` verifies WCAG AA 4.5:1 text & WCAG 1.4.11 3.0:1 `controlBorder` |
| `M0-06` | Wireframes | 8 standalone annotated SVG wireframes + interactive review studio | **In progress** | `docs/design/wireframes/01-main-window.svg` .. `08-about-developer.svg` exported and XML-validated; remains **In progress** until Syed Hamza Ali Shah explicitly approves all 8 wireframes |
| `M0-07` | Supply Chain | Dependency policy, `cargo-deny` rules, `package-lock.json`, `rust-toolchain.toml` (`1.100.1`), SHA-pinned CI (`ubuntu-24.04` & `windows-2025`), `format.yml`, `virt-probe.yml` | **Done (tested)** | Verified in **CI run #5 (commit `25b3d49`)** via `.github/workflows/ci.yml`: `cargo-deny`, `cargo-audit`, and CycloneDX SBOM passed (`libc` & `windows-sys` documented in `docs/third-party.md`; awaiting pasted post-`cc7877d` full green run URL) |
| `M0-08` | Hypervisor Core | Cargo workspace & `crates/romi-hv` (`Hypervisor` trait, typed `VmExit`s, `#![forbid(unsafe_code)]` outside backends, conformance suite + `#[cfg(test)]` mock) | **Done (tested)** | Green on both `ubuntu-24.04` and `windows-2025` in **CI run #5 (commit `25b3d49`)** via `.github/workflows/ci.yml` (awaiting pasted current full green run URL). **The `#[cfg(test)]` in-memory mock is NOT a hypervisor backend.** |
| `M0-09` | Hypervisor Linux | KVM backend booting tiny real-mode guest writing `"OK\n"` to COM1 (`0x3F8`) | **In progress** | Prior **CI run `48307294230` (`ubuntu-24.04`)** showed `/dev/kvm` permissions + `test kvm_real_mode_guest_prints_ok_and_halts ... ok` (`1 passed`), **before** `GUEST OUTPUT: "OK\n"` logging was added to `crates/romi-hv/tests/kvm_guest.rs`. Remains **In progress** until a new linked CI run shows both (a) `/dev/kvm` diagnostics and (b) `GUEST OUTPUT: "OK\n"`. Limits: Linux/KVM only; no kernel boot yet (`M1`). |
| `M0-10` | Hypervisor Windows | WHP backend running identical serial-port conformance guest (`"OK\n"` to COM1) on Windows 10/11 | **In progress** | Prior **CI run `48472588039` (commit `cc7877d`, `windows-2025`)** printed `test whp_real_mode_guest_prints_ok_and_halts ... ok`, **before** `ROMI_REQUIRE_HV=1` panic enforcement and `GUEST OUTPUT: "OK\n"` logging were added. Remains **In progress** until a linked CI run shows both (a) `HypervisorPlatform` / `WHvGetCapability` diagnostic output and (b) `GUEST OUTPUT: "OK\n"` (turns **Blocked** if `ROMI_REQUIRE_HV=1` fails because WHP is unavailable on `windows-2025`). |

---

## CI Runs Ledger

- `M0-07` & `M0-08` (`.github/workflows/ci.yml` on `ubuntu-24.04` & `windows-2025`): **Green — CI run #5 (commit `25b3d49`)** (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo build`, `cargo test --workspace`, `cargo-deny`, `cargo-audit`, and CycloneDX SBOM passed on both OSes; awaiting pasted current green run URL for post-`cc7877d` changes).
- `M0-09` (`/dev/kvm` real-mode `"OK\n"` guest test via `ci.yml` on `ubuntu-24.04`): **In progress** — Historical run `48307294230` logged `test kvm_real_mode_guest_prints_ok_and_halts ... ok` (`1 passed`) before `GUEST OUTPUT: "OK\n"` output was added; requires a fresh linked CI run showing both `/dev/kvm` diagnostics and `GUEST OUTPUT: "OK\n"`.
- `M0-10` (WHP real-mode `"OK\n"` guest test via `ci.yml` on `windows-2025`): **In progress** — Historical run `48472588039` (`cc7877d`) logged `test whp_real_mode_guest_prints_ok_and_halts ... ok` before `ROMI_REQUIRE_HV=1` and `GUEST OUTPUT: "OK\n"` were added; requires a fresh linked CI run with `ROMI_REQUIRE_HV=1` showing both the diagnostic probe result and `GUEST OUTPUT: "OK\n"` (or marks `M0-10` **Blocked** if WHP is absent on `windows-2025`).
- Virtualization host probe (`virt-probe.yml`): **Run `48203885262`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48203885262`) — _awaiting verbatim Linux and Windows probe output pastes (placeholders `[paste]` were left unfilled)._

---

## Open `STUB(romi)` Ledger (Charter Rule 2)

Every unimplemented backend, decoding path, or UI surface in the repository is listed below (KVM M0 stubs in `crates/romi-hv/src/kvm.rs` were replaced by the KVM backend, while WHP `MemoryAccess` decoding in `crates/romi-hv/src/whp.rs` remains stubbed for `M1`):

| Marker | Location | Milestone | Description / Blocker |
| :--- | :--- | :--- | :--- |
| `STUB(romi):qt6-shell` | `ui/README.md` | `M2` | Held at `M0-06` wireframe approval gate |
| `STUB(romi):hv-whp-mmio-size` | `crates/romi-hv/src/whp.rs` | `M1` | `WHvRunVpExitReasonMemoryAccess` hardcodes `size: 1` without decoding `InstructionBytes` |
| `STUB(romi):hv-whp-mmio-value` | `crates/romi-hv/src/whp.rs` | `M1` | `WHvRunVpExitReasonMemoryAccess` hardcodes `value: 0` without decoding write operand |

---

## Verification Commands

```bash
# Design studio (runs in sandbox & CI)
npm run generate:tokens
npm run generate:wireframes
npm test
npm run lint
npm run build

# Rust workspace (runs via GitHub Actions ubuntu-24.04 & windows-2025)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
cargo test --workspace
```
