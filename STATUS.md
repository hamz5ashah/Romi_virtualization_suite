# Romi — Honest Status Ledger (`STATUS.md`)

Last updated: December 2026
Active milestone: **M0 · Foundation**

## Current Environment Constraints (Honest Scope Disclosure)

This workspace is a Linux gVisor container (`4.19.0-gvisor x86_64`) provisioned with Node.js / Vite / TypeScript.
The following host capabilities required for native M0 binary execution are **absent** in this container:

- `rustc` / `cargo` (Rust stable toolchain) — **Blocked**
- `/dev/kvm` hardware virtualization device — **Blocked**
- Windows 10/11 host + Windows Hypervisor Platform (WHP) SDK — **Blocked**
- Qt 6 Widgets / CMake / C++17 desktop build environment — **Blocked**

No Rust or Qt binaries are claimed as compiled or tested here. No benchmarks have been run.

## M0 Task Status

| ID | Deliverable | Status | Verification |
| --- | --- | --- | --- |
| M0-01 | `CHARTER.md`, `STATUS.md`, `FEATURES.md`, `SECURITY.md`, `about.toml` | Done (tested) | Files present; `about.toml` parser unit-tested via `node:test` |
| M0-02 | M0 Architecture Decision Records (`ADR-0001` through `ADR-0006`) | Done (tested) | Complete ADRs rendered and auditable in M0 Workbench |
| M0-03 | Threat Model v1 (`docs/threat-model/v1.md` & Workbench matrix) | Done (tested) | Trust boundaries, Linux/Windows sandboxes, fuzz surfaces documented |
| M0-04 | Custom vector Romi heart mark (16–512 px, 4 variants) & VM icon grid | Done (tested) | Custom SVG verified in headless Chromium; zero emoji fallback |
| M0-05 | Design tokens (`docs/design/tokens.json`) & Component Inventory | Done (tested) | All Light / Dark / High-Contrast pairs verified >= WCAG AA via unit tests |
| M0-06 | 8 annotated SVG wireframes (Main, Console, VM Settings, Network, Snapshots, New VM, Preferences, About) | Done (tested) | Rendered, inspected in Chromium, awaiting owner sign-off before Qt screens |
| M0-07 | Dependency policy (`docs/third-party.md`) & CI plan | Done (tested) | Pre-approved exceptions and SBOM/cargo-deny/cargo-audit workflow specified |
| M0-08 | Rust workspace (`crates/romi-hv`) + `Hypervisor` trait | Blocked | Blocked: `rustc`/`cargo` unavailable in gVisor web sandbox |
| M0-09 | KVM backend + tiny serial-port guest conformance test | Blocked | Blocked: `/dev/kvm` unavailable in gVisor web sandbox |
| M0-10 | WHP backend + tiny serial-port guest conformance test on Windows | Blocked | Blocked: Windows 10/11 host & WHP SDK unavailable in sandbox |

## `STUB(romi)` Ledger

| Identifier | Location | Reason |
| --- | --- | --- |
| `STUB(romi):hv-kvm-backend` | `crates/romi-hv` (not yet compiled) | Requires Linux host with Rust stable + `/dev/kvm` |
| `STUB(romi):hv-whp-backend` | `crates/romi-hv` (not yet compiled) | Requires Windows 10 22H2 / 11 host with WHP enabled |
| `STUB(romi):qt6-shell` | `ui/` (held at M0 wireframe gate) | Requires owner wireframe approval + Qt 6 toolchain |
