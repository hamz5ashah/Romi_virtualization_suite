# Romi — Honest Project Status Ledger

**Owner:** Syed Hamza Ali Shah  
**Active Milestone:** `M0` — Foundation, ADRs, Threat Model, Design System, Wireframes, and Hypervisor Harness  
**Approved Path:** Option A (use `tools/design-studio/` for M0 wireframe sign-off, then hand off `M0-08` natively to Linux/Windows).

---

## Status Definitions

- **Done (tested):** Executable code or generated assets that exist on disk and pass automated tests in this environment.
- **Written:** Governance, architecture, policy, or threat-model documentation written to disk (documentation is never marked "tested").
- **In progress:** Artifacts exist on disk, but an external sign-off gate or native CI execution has not yet completed.
- **Blocked:** Requires hardware, OS APIs, or toolchains absent from this container (`Linux 4.19.0-gvisor x86_64`).
- **Planned:** Scheduled for a later milestone.

---

## M0 Deliverable Status

| ID | Area | Deliverable | Status | Verified Files / Evidence |
| :--- | :--- | :--- | :--- | :--- |
| `M0-01` | Governance | Verbatim `CHARTER.md`, `STATUS.md`, `FEATURES.md`, `SECURITY.md`, empty `about.toml` | **Written** | `CHARTER.md`, `STATUS.md`, `FEATURES.md`, `SECURITY.md`, `about.toml` (`about.toml` parser unit-tested via `npm test`) |
| `M0-02` | Architecture | M0 ADRs (`ADR-0001` through `ADR-0007`, including Windows lazy memory restore) | **Written** | `docs/adr/ADR-0001-process-isolation.md` .. `docs/adr/ADR-0007-windows-lazy-memory-restore.md` |
| `M0-03` | Security | Threat Model v1 | **Written** | `docs/threat-model/v1.md` |
| `M0-04` | Brand & Icons | Custom SVG Romi heart mark (4 detailed + 4 simplified small-size `<= 32 px` variants) & 14 single-stroke VM icons | **Done (tested)** | `docs/design/brand/romi-heart-{,small-}{color-light,color-dark,mono-light,mono-dark}.svg`, verified valid SVG with zero emoji glyphs and zero inner vessel lines at 16/24/32 px |
| `M0-05` | Design System | `docs/design/tokens.json` -> generated CSS/TS tokens (`controlBorder >= 3:1`, system fonts only) & Component Inventory | **Done (tested)** | `docs/design/tokens.json`, `docs/design/component-inventory.md`, `tools/design-studio/src/generated/tokens.{css,ts}`; `npm test` verifies WCAG AA 4.5:1 text & WCAG 1.4.11 3.0:1 `controlBorder` |
| `M0-06` | Wireframes | 8 standalone annotated SVG wireframes + interactive review studio | **In progress** | `docs/design/wireframes/01-main-window.svg` .. `08-about-developer.svg` (using simplified small-size heart in About wireframe) exported and XML-validated; remains **In progress** until Syed Hamza Ali Shah explicitly approves all 8 wireframes |
| `M0-07` | Supply Chain | Dependency policy, `cargo-deny` rules, `package-lock.json`, and SHA-pinned GitHub Actions CI (`cargo-deny`, `cargo-audit`, CycloneDX SBOM) | **In progress** | `docs/third-party.md`, `tools/deny.toml`, `package-lock.json`, `.github/workflows/ci.yml` (all actions pinned to 40-char commit SHAs) written; remains **In progress** until first native CI run against `Cargo.toml` |
| `M0-08` | Hypervisor Core | Rust workspace & unified `Hypervisor` trait (`crates/romi-hv`) | **Blocked** | Blocked in gVisor sandbox (`rustc`/`cargo` not installed). Ready to start natively in `crates/` |
| `M0-09` | Hypervisor Linux | KVM backend booting tiny x86-64 guest writing to COM1 (`0x3F8`) | **Blocked** | Blocked in gVisor sandbox (`/dev/kvm` unavailable) |
| `M0-10` | Hypervisor Windows | WHP backend running identical serial-port conformance guest on Windows 10/11 | **Blocked** | Blocked in gVisor sandbox (requires Windows 10/11 host + `WinHvPlatform.dll`) |

---

## Container Environment Probe

- **Kernel:** `Linux localhost 4.19.0-gvisor x86_64`
- **Available:** `node`, `npm`, `npx`, `python3`, `g++`
- **Unavailable:** `rustc`, `cargo`, `cmake`, `qmake6`, Qt 6 SDK, `/dev/kvm`, Windows Hypervisor Platform SDK

---

## Open `STUB(romi)` Ledger (Charter Rule 2)

| Marker | Location | Milestone | Blocker |
| :--- | :--- | :--- | :--- |
| `STUB(romi):hv-kvm-backend` | `crates/README.md` | `M0` | No `rustc`/`cargo` or `/dev/kvm` in gVisor container |
| `STUB(romi):hv-whp-backend` | `crates/README.md` | `M0` | No Windows 10/11 host or `WinHvPlatform.dll` in container |
| `STUB(romi):qt6-shell` | `ui/README.md` | `M2` | Held at `M0-06` wireframe approval gate; Qt 6 not installed in container |

---

## Verification Commands (Runnable in This Repo)

```bash
npm run generate:tokens
npm run generate:wireframes
npm test
npm run lint
npm run build
```
