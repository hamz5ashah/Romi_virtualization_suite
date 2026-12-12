# Romi — Honest Project Status Ledger

**Owner:** Syed Hamza Ali Shah  
**License:** Proprietary — all rights reserved (see `LICENSE`); not open source.  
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
| `M0-06` | Wireframes | 8 standalone annotated SVG wireframes + interactive review studio | **In progress** | `docs/design/wireframes/01-main-window.svg` .. `08-about-developer.svg` exported and XML-validated; remains **In progress** until Syed Hamza Ali Shah explicitly approves all 8 wireframes. **`M0` is complete only when the owner approves the 8 wireframes.** |
| `M0-07` | Supply Chain | Dependency policy, `cargo-deny` rules, `package-lock.json`, `rust-toolchain.toml` (`1.100.1`), SHA-pinned CI (`ubuntu-24.04` & `windows-2025`), `format.yml`, `virt-probe.yml` | **Done (tested)** | Verified in **CI run `48732973662`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48732973662`, commit `6612eab`, all 4 jobs green; prior runs `48708198487`, `48685424834`, #5 commit `25b3d49`): `cargo-deny`, `cargo-audit`, and CycloneDX SBOM artifact `romi-cyclonedx-sbom` (`sha256:044132ce37593e7576b0b39557b2217505c852b1b2850bc059253a64a2858edd`) passed (`libc` & `windows-sys` documented in `docs/third-party.md`) |
| `M0-08` | Hypervisor Core | Cargo workspace & `crates/romi-hv` (`Hypervisor` trait, typed `VmExit`s, `#![forbid(unsafe_code)]` outside backends, conformance suite + `#[cfg(test)]` mock) | **Done (tested)** | Green on both `ubuntu-24.04` and `windows-2025` in **CI run `48732973662`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48732973662`, commit `6612eab`, all 4 jobs green; prior runs `48708198487`, `48685424834`, #5 commit `25b3d49`). **The `#[cfg(test)]` in-memory mock is NOT a hypervisor backend.** |
| `M0-09` | Hypervisor Linux | KVM backend booting tiny real-mode guest writing `"OK\n"` to COM1 (`0x3F8`) | **Done (tested)** | Verified in **CI run `48685424834`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48685424834`, all 4 jobs green; prior run `48307294230`) on `ubuntu-24.04` job summary: `GUEST OUTPUT: "OK\n"` and `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.02s`. **Scope:** real-mode, one vCPU, writes `"OK\n"` to COM1 (`0x3F8`) and halts. No interrupts, no 64-bit mode, no kernel boot yet (`M1`). |
| `M0-10` | Hypervisor Windows | WHP backend running identical serial-port conformance guest (`"OK\n"` to COM1) on Windows 10/11 | **Done (tested)** | Verified in **CI run `48685424834`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48685424834`, all 4 jobs green) on `windows-2025` job summary: `HypervisorPlatform State: Enabled`; `Win32_ComputerSystem.HypervisorPresent: True`; `WHvGetCapability(WHvCapabilityCodeHypervisorPresent) -> HRESULT=0x00000000, HypervisorPresent=True, Written=4`; `GUEST OUTPUT: "OK\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`. **Scope:** real-mode, one vCPU, writes `"OK\n"` to COM1 (`0x3F8`) and halts. No interrupts, no 64-bit mode, no kernel boot yet (`M1`). |

---

## M1 Deliverable Status (`M1-01`..`M1-03` Done; `M1-04` In progress; `ADR-0009`..`ADR-0012` Accepted)

| ID | Area | Deliverable | Status | Verified Files / Evidence |
| :--- | :--- | :--- | :--- | :--- |
| `M1-01` | 64-bit Long Mode | Shared 64-bit long-mode guest in `conformance.rs` (`PML4 -> PDPT -> PD` 2 MiB identity map for 1 GiB, GDT, `"OK64\n"` to COM1 + `HLT`) on both KVM & WHP via `tests/long_mode_guest.rs`, plus `ADR-0009` (interrupts/timers architecture, doc only) | **Done (tested)** | Verified green in **CI run `48732973662`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48732973662`, commit `6612eab`, all 4 jobs green; prior run `48708198487`, commit `0a69771`) — `M1-01 (ubuntu-24.04 / KVM)`: `GUEST OUTPUT: "OK64\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s`; `M1-01 (windows-2025 / WHP)`: `HypervisorPresent=True`; `GUEST OUTPUT: "OK64\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`. **Scope:** single vCPU, 64-bit long mode, identity-mapped 2 MiB pages for 1 GiB, GDT, writes `"OK64\n"` to COM1 and halts. **Limits:** no interrupts/timers, no CPUID configuration, no device bus, no kernel boot. (`ADR-0009` Accepted 2026-12-11.) |
| `M1-02` | Devices & UART | `crates/romi-devices` (`PortIoBus`, `Uart16550` 16550A model, `SerialSink` + `InMemorySink`, `#![forbid(unsafe_code)]`), `conformance::run_until_halt` (`RAX` width-preserving `IN` injection + LSR-polling guest `"UART\n"`), and `ADR-0010` (CI guest Linux kernel & initramfs, doc only) | **Done (tested)** | Verified in **CI run `48732973662`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48732973662`, commit `6612eab`, all 4 jobs green) — `M1-02 (ubuntu-24.04 / KVM)`: `GUEST OUTPUT: "UART\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`; `M1-02 (windows-2025 / WHP)`: `HypervisorPresent=True`; `GUEST OUTPUT: "UART\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`. **Scope:** PortIoBus plus a 16550A UART model (scratch, loopback, FIFO enable and IIR identification), served through the shared conformance helper including PIO IN injection into RAX. **Limits:** no interrupt delivery to the guest yet; no kernel boot; no other devices. (`ADR-0010` Accepted 2026-12-11.) |
| `M1-03` | Interrupts & Timers | `crates/romi-hv/src/mmio_decode.rs` (`#![forbid(unsafe_code)]` `MOV` width/value decoder + `ADR-0011`), `VmConfig::with_lapic()` + `inject_interrupt` (`KVM_CAP_SPLIT_IRQCHIP` + `KVM_SIGNAL_MSI` + `KVM_EXIT_IOAPIC_EOI` on Linux; `WHvX64LocalApicEmulationModeXApic` + `WHvRequestInterrupt` + `WHvRunVpExitReasonX64ApicEoi` on Windows), `crates/romi-devices` (`MmioBus`, `Ioapic`, `Pit8254`, `Pic8259`), and conformance/CI gates `mmio_guest` (`"MMIO64\n"`) + `interrupt_guest` (`"IRQ\n"`, `"TICK\n"`) | **Done (tested)** | Verified in **CI run `48918779000`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48918779000`, commit `0841efd`, all 4 jobs green; the `ci.yml` evidence gates require `GUEST OUTPUT: "MMIO64\n"`, `GUEST OUTPUT: "IRQ\n"`, `GUEST OUTPUT: "TICK\n"`, and `test result: ok. 1 passed` on both `ubuntu-24.04` / KVM and `windows-2025` / WHP under `ROMI_REQUIRE_HV=1`). (`ADR-0011` Accepted 2026-12-11.) |
| `M1-04` | Linux Kernel Boot | Pinned `linux-6.12.107` CI recipe (`tools/guest-kernel/` + `prepare-guest-kernel` job), `ADR-0012` (minimal MP Table), x86-64 `bzImage` boot-protocol loader (`crates/romi-hv/src/linux_boot.rs`), `CmosRtc`/`Kbd8042`/`SystemControlPort` + PIT ch2 gate (`crates/romi-devices`), per-vCPU CPUID APIC IDs (`kvm.rs`), and `boot_linux_to_init` (`tests/linux_boot_guest.rs`) | **In progress** | Implementation, unit tests, and dual-OS `ROMI_REQUIRE_HV=1` CI steps on disk (`ci.yml`); remains **In progress** until a green CI run URL proves `GUEST OUTPUT: "ROMI INIT OK\n"` and `test result: ok. 1 passed` on both `ubuntu-24.04` (KVM) and `windows-2025` (WHP). |

---

## CI Runs Ledger

- `M1-03` (64-bit MMIO widths `"MMIO64\n"`, UART THRE IRQ4 wakeup `"IRQ\n"`, and LAPIC one-shot timer `"TICK\n"` via `ci.yml` on `ubuntu-24.04` & `windows-2025`): **Passed — CI run `48918779000`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48918779000`, commit `0841efd`, all 4 jobs green; `ci.yml` evidence gates required `MMIO64`, `IRQ`, and `TICK` plus `1 passed` on both OSes).
- `M0-07` & `M0-08` (`.github/workflows/ci.yml` on `ubuntu-24.04` & `windows-2025`): **Green — CI run `48732973662`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48732973662`, commit `6612eab`, all 4 jobs green; prior runs `48708198487`, `48685424834`, #5 commit `25b3d49`). SBOM artifact `romi-cyclonedx-sbom`, `sha256:044132ce37593e7576b0b39557b2217505c852b1b2850bc059253a64a2858edd`.
- `M1-01` (64-bit long-mode `"OK64\n"` guest test via `ci.yml` on `ubuntu-24.04` & `windows-2025`): **Passed — CI run `48732973662`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48732973662`, commit `6612eab`, all 4 jobs green; prior run `48708198487`, commit `0a69771`):
  - `M1-01 (ubuntu-24.04 / KVM)`: `GUEST OUTPUT: "OK64\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s`
  - `M1-01 (windows-2025 / WHP)`: `HypervisorPresent=True`; `GUEST OUTPUT: "OK64\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`
  - Scope: single vCPU, 64-bit long mode, identity-mapped 2 MiB pages for 1 GiB, GDT, writes `"OK64\n"` to COM1 and halts.
  - Limits: no interrupts/timers, no CPUID configuration, no device bus, no kernel boot.
- `M1-02` (16550A UART + `PortIoBus` LSR-polling `"UART\n"` guest test via `ci.yml` on `ubuntu-24.04` & `windows-2025`): **Passed — CI run `48732973662`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48732973662`, commit `6612eab`, all 4 jobs green):
  - `M1-02 (ubuntu-24.04 / KVM)`: `GUEST OUTPUT: "UART\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`
  - `M1-02 (windows-2025 / WHP)`: `HypervisorPresent=True`; `GUEST OUTPUT: "UART\n"`; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`
  - Scope: PortIoBus plus a 16550A UART model (scratch, loopback, FIFO enable and IIR identification), served through the shared conformance helper including PIO IN injection into RAX.
  - Limits: no interrupt delivery to the guest yet; no kernel boot; no other devices.
- `M0-09` (`/dev/kvm` real-mode `"OK\n"` guest test via `ci.yml` on `ubuntu-24.04`): **Passed — CI run `48685424834`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48685424834`, all 4 jobs green; prior run `48307294230`), job summary:
  - `GUEST OUTPUT: "OK\n"`
  - `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.02s`
  - Scope: real-mode, one vCPU, writes `"OK\n"` to COM1 (`0x3F8`) and halts. No interrupts, no 64-bit mode, no kernel boot yet (`M1`).
- `M0-10` (WHP real-mode `"OK\n"` guest test via `ci.yml` on `windows-2025`): **Passed — CI run `48685424834`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48685424834`, all 4 jobs green), job summary:
  - `HypervisorPlatform State: Enabled`
  - `Win32_ComputerSystem.HypervisorPresent: True`
  - `WHvGetCapability(WHvCapabilityCodeHypervisorPresent) -> HRESULT=0x00000000, HypervisorPresent=True, Written=4`
  - `GUEST OUTPUT: "OK\n"`
  - `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
  - Scope: real-mode, one vCPU, writes `"OK\n"` to COM1 (`0x3F8`) and halts. No interrupts, no 64-bit mode, no kernel boot yet (`M1`).
- Virtualization host probe (`virt-probe.yml`, prior run `48203885262`): superseded by the `ROMI_REQUIRE_HV=1` gate and guest-output checks in `ci.yml` (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48685424834`).

---

## Open `STUB(romi)` Ledger (Charter Rule 2)

Every unimplemented backend, decoding path, or UI surface in the repository is listed below (KVM M0 stubs in `crates/romi-hv/src/kvm.rs` and WHP `MemoryAccess` decoding stubs in `crates/romi-hv/src/whp.rs` were resolved via `crates/romi-hv/src/mmio_decode.rs` per `ADR-0011`):

| Marker | Location | Milestone | Description / Blocker |
| :--- | :--- | :--- | :--- |
| `STUB(romi):qt6-shell` | `ui/README.md` | `M2` | Held at `M0-06` wireframe approval gate |

---

## Known Issues

- **M1-03 Windows CI WHP `0xC0370008` resolved:** Serialization via `WHP_PARTITION_LOCK`, `--test-threads=1`, and the `0xFEE0_0000` LAPIC range check resolved the prior failure; all 4 jobs passed in CI run `48918779000` (`0841efd`).
- **M1-04 `KERNEL_SHA256` pin pending first green `prepare-guest-kernel` run:** `tools/guest-kernel/KERNEL_SHA256` is intentionally omitted until the first `prepare-guest-kernel` run outputs the `linux-6.12.107.tar.xz` digest from kernel.org (verified by GPG signature against `torvalds@kernel.org` / `gregkh@kernel.org`) and the owner pins it.
- CI actions target Node.js 20 (deprecation warning). Update them only after verifying the new commit SHAs against the real action repositories.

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
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
cargo test --workspace -- --test-threads=1
```
