# Romi — Honest Project Status Ledger

**Owner:** Syed Hamza Ali Shah  
**Active Milestone:** `M0` — Foundation, ADRs, Threat Model, Design System, Wireframes, and Hypervisor Harness  
**Build & Test Environment:** Node/Design Studio runs locally; Rust/KVM/WHP builds and tests run via GitHub Actions (`ubuntu-24.04` and `windows-2025`).

---

## Status Definitions

- **Done (tested):** Executable code or generated assets on disk that pass automated tests in their target environment (for Rust/M0-08+, green GitHub Actions CI on both `ubuntu-24.04` and `windows-2025` with a linked run).
- **Written:** Governance, architecture, policy, or threat-model documentation written to disk (documentation is never marked "tested").
- **In progress:** Implementation or workflows exist on disk, awaiting owner approval or a green CI run URL.
- **Blocked:** Awaiting host virtualization probe results (`.github/workflows/virt-probe.yml`) and `ADR-0008` approval.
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
| `M0-07` | Supply Chain | Dependency policy, `cargo-deny` rules, `package-lock.json`, `rust-toolchain.toml` (`1.100.1`), SHA-pinned CI (`ubuntu-24.04` & `windows-2025`), `format.yml`, `virt-probe.yml` | **In progress** | `docs/third-party.md`, `tools/deny.toml`, `package-lock.json`, `rust-toolchain.toml`, `.github/workflows/{ci,format,virt-probe}.yml`; awaiting green CI run |
| `M0-08` | Hypervisor Core | Cargo workspace & `crates/romi-hv` (`Hypervisor` trait, typed `VmExit`s, `#![forbid(unsafe_code)]` outside backends, conformance suite + `#[cfg(test)]` in-memory mock) | **In progress** | `Cargo.toml`, `rust-toolchain.toml`, `crates/romi-hv/Cargo.toml`, `crates/romi-hv/src/{lib,error,memory,regs,traits,conformance,mock,kvm,whp}.rs`, `crates/romi-hv/tests/public_api.rs`; **stays In progress until CI is green on both `ubuntu-24.04` & `windows-2025` (prior runs hit `cargo fmt --check` and `cargo-audit` MSRV >= 1.95 on 1.92.0; bumped to Rust 1.100.1)** |
| `M0-09` | Hypervisor Linux | KVM backend booting tiny x86-64 guest writing to COM1 (`0x3F8`) | **Blocked** | Blocked until owner runs `.github/workflows/virt-probe.yml` on `ubuntu-24.04` and approves `ADR-0008`. Test-only mock does not count as a KVM backend. |
| `M0-10` | Hypervisor Windows | WHP backend running identical serial-port conformance guest on Windows 10/11 | **Blocked** | Blocked until owner runs `.github/workflows/virt-probe.yml` on `windows-2025` and approves `ADR-0008`. Test-only mock does not count as a WHP backend. |

---

## CI Runs Ledger

- `M0-08` (`ci.yml` on `ubuntu-24.04` & `windows-2025`): **In progress** — prior run failed `cargo fmt --all -- --check` and `cargo-audit` compilation (`rustc >= 1.95` required vs `1.92.0`); bumped `rust-toolchain.toml` to `1.100.1` and aligned `ci.yml` + `format.yml`.
- Virtualization host probe (`virt-probe.yml`): _Pending manual `workflow_dispatch` & pasted results_

---

## Open `STUB(romi)` Ledger (Charter Rule 2)

Every unimplemented backend or UI surface in the repository is listed below:

| Marker | Location | Milestone | Description / Blocker |
| :--- | :--- | :--- | :--- |
| `STUB(romi):hv-kvm-open` | `crates/romi-hv/src/kvm.rs` (`KvmHypervisor::open`) | `M0-09` | Open `/dev/kvm` & verify API v12; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-create-vm` | `crates/romi-hv/src/kvm.rs` (`KvmHypervisor::create_vm`) | `M0-09` | `KVM_CREATE_VM` ioctl; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-map-memory` | `crates/romi-hv/src/kvm.rs` (`KvmVm::map_memory`) | `M0-09` | `KVM_SET_USER_MEMORY_REGION` map; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-unmap-memory` | `crates/romi-hv/src/kvm.rs` (`KvmVm::unmap_memory`) | `M0-09` | `KVM_SET_USER_MEMORY_REGION` unmap; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-create-vcpu` | `crates/romi-hv/src/kvm.rs` (`KvmVm::create_vcpu`) | `M0-09` | `KVM_CREATE_VCPU` + `mmap(kvm_run)`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-vcpu-run` | `crates/romi-hv/src/kvm.rs` (`KvmVcpu::run`) | `M0-09` | `KVM_RUN` exit decode loop; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-get-regs` | `crates/romi-hv/src/kvm.rs` (`KvmVcpu::get_regs`) | `M0-09` | `KVM_GET_REGS`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-set-regs` | `crates/romi-hv/src/kvm.rs` (`KvmVcpu::set_regs`) | `M0-09` | `KVM_SET_REGS`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-get-sregs` | `crates/romi-hv/src/kvm.rs` (`KvmVcpu::get_sregs`) | `M0-09` | `KVM_GET_SREGS`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-kvm-set-sregs` | `crates/romi-hv/src/kvm.rs` (`KvmVcpu::set_sregs`) | `M0-09` | `KVM_SET_SREGS`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-probe` | `crates/romi-hv/src/whp.rs` (`WhpHypervisor::open`) | `M0-10` | `WHvGetCapability` probe; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-create-partition` | `crates/romi-hv/src/whp.rs` (`WhpHypervisor::create_vm`) | `M0-10` | `WHvCreatePartition` + `WHvSetupPartition`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-map-gpa-range` | `crates/romi-hv/src/whp.rs` (`WhpVm::map_memory`) | `M0-10` | `WHvMapGpaRange`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-unmap-gpa-range` | `crates/romi-hv/src/whp.rs` (`WhpVm::unmap_memory`) | `M0-10` | `WHvUnmapGpaRange`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-create-vp` | `crates/romi-hv/src/whp.rs` (`WhpVm::create_vcpu`) | `M0-10` | `WHvCreateVirtualProcessor`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-run-vp` | `crates/romi-hv/src/whp.rs` (`WhpVcpu::run`) | `M0-10` | `WHvRunVirtualProcessor`; awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-get-regs` | `crates/romi-hv/src/whp.rs` (`WhpVcpu::get_regs`) | `M0-10` | `WHvGetVirtualProcessorRegisters` (GP); awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-set-regs` | `crates/romi-hv/src/whp.rs` (`WhpVcpu::set_regs`) | `M0-10` | `WHvSetVirtualProcessorRegisters` (GP); awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-get-sregs` | `crates/romi-hv/src/whp.rs` (`WhpVcpu::get_sregs`) | `M0-10` | `WHvGetVirtualProcessorRegisters` (sregs); awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):hv-whp-set-sregs` | `crates/romi-hv/src/whp.rs` (`WhpVcpu::set_sregs`) | `M0-10` | `WHvSetVirtualProcessorRegisters` (sregs); awaiting `virt-probe.yml` & `ADR-0008` |
| `STUB(romi):qt6-shell` | `ui/README.md` | `M2` | Held at `M0-06` wireframe approval gate |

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
