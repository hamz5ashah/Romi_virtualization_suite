# Romi — Milestone Feature Matrix (M0–M10)

Every status in this matrix follows Charter Rule 2:
- Documentation deliverables are marked **Written** (never "tested").
- Tested code and generated assets are marked **Done (tested)**.
- Items awaiting owner approval (`M0-06`) or first native CI execution (`M0-07`) are marked **In progress**.
- Items requiring native Rust, `/dev/kvm`, Windows WHP, or Qt 6 are marked **Blocked** in this gVisor container.

| ID | Milestone | Area | Deliverable | Status | Acceptance Gate |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `M0-01` | M0 | Governance | Verbatim `CHARTER.md`, `STATUS.md`, `FEATURES.md`, `SECURITY.md`, empty `about.toml` | **Written** | All root files exist on disk; `about.toml` empty-field parser behavior unit-tested via `npm test` |
| `M0-02` | M0 | Architecture | `docs/adr/ADR-0001..0007.md` (including `ADR-0007` Windows lazy memory restore + prototype plan) | **Written** | All 7 ADR Markdown files exist in `docs/adr/` with context, decision, alternatives, security impact, and prototype plan |
| `M0-03` | M0 | Security | Threat Model v1 (`docs/threat-model/v1.md`) | **Written** | `docs/threat-model/v1.md` documents hostile-guest surfaces, Linux/Windows sandbox matrices, and fuzz plan |
| `M0-04` | M0 | Brand & Icons | Custom SVG Romi heart mark (`docs/design/brand/`) & 14 VM icons | **Done (tested)** | 4 standalone SVG variants exported, valid XML, zero emoji glyphs, zero hardcoded hex in components |
| `M0-05` | M0 | Design System | `docs/design/tokens.json` -> generated CSS/TS tokens (`controlBorder >= 3:1`, system fonts) & `docs/design/component-inventory.md` | **Done (tested)** | `npm run generate:tokens` + `npm test` pass WCAG AA 4.5:1 text & WCAG 1.4.11 3.0:1 `controlBorder` across all 3 themes |
| `M0-06` | M0 | Wireframes | 8 standalone annotated SVG wireframes (`docs/design/wireframes/01..08.svg`) + `tools/design-studio/` | **In progress** | All 8 standalone SVGs exported and valid XML; remains **In progress** until owner approves all 8 screens |
| `M0-07` | M0 | Supply Chain | `docs/third-party.md`, `tools/deny.toml`, `.github/workflows/ci.yml` (`cargo-deny`, `cargo-audit`, CycloneDX SBOM) | **In progress** | Workflow and policy files written; remains **In progress** until first native CI run against `Cargo.toml` |
| `M0-08` | M0 | Hypervisor Core | Rust workspace & `Hypervisor` trait (`crates/romi-hv`) | **Blocked** | `cargo test --workspace` passes with `#![forbid(unsafe_code)]` on safe crates (native Linux/Windows handoff) |
| `M0-09` | M0 | Hypervisor Linux | KVM backend booting tiny x86-64 guest writing to COM1 (`0x3F8`) | **Blocked** | Conformance test boots payload on `/dev/kvm` and captures exact serial output |
| `M0-10` | M0 | Hypervisor Windows | WHP backend running identical serial-port guest on Windows 10/11 | **Blocked** | Identical conformance suite passes on Windows 10 22H2 / 11 with Hyper-V / VBS / WSL2 enabled |
| `M1-01` | M1 | Virtual Hardware | Memory map, APIC/IOAPIC, HPET/RTC, 16550 UART, PCIe root, Linux direct boot | **Planned** | `romictl run` boots unmodified mainline Linux kernel to interactive serial shell on KVM & WHP |
| `M2-01` | M2 | Desktop & Qt GUI | UEFI (EDK II), framebuffer, xHCI HID, AHCI CD-ROM, NVMe, e1000e + user-mode NAT, first Qt 6 shell | **Planned** | Linux desktop ISO boots via UEFI inside Qt 6 shell (starts only after `M0-06` approval) |
| `M3-01` | M3 | Windows & Storage | Secure Boot, vTPM 2.0, Windows 10/11 inbox-driver boot, `.rvd` v1 + disk snapshots | **Planned** | Unmodified Windows 11 ISO installs and boots on inbox drivers; CoW snapshot < 200 ms |
| `M4-01` | M4 | Guest Tools | Linux & Windows agents, clipboard, resize, time sync, IP report, shared folders, Easy Install | **Planned** | OS selection to finished desktop in `<= 4` user actions with zero mid-install prompts |
| `M5-01` | M5 | Networking & IO | Virtual Network Editor, bridged mode (TAP/NDIS), port-forwarding, pcapng, conditioning, USB, HDA audio | **Planned** | Bridged traffic, pcapng capture, latency injection, and USB passthrough pass CI |
| `M6-01` | M6 | Snapshots & Protection | Snapshot Manager, linked/instant clones, lazy resume (`ADR-0007`), AES-256-XTS encryption, `.romipkg`, disk converters | **Planned** | 8 GB VM resume < 1 s; instant clone running < 2 s; VMDK/VHDX/VDI/QCOW2 import verified |
| `M7-01` | M7 | Performance | Virtio paravirtual drivers, ballooning, `io_uring`/IOCP, multi-queue I/O, `romi-bench` vs Workstation Pro | **Planned** | Published `romi-bench` results verify Section 8 targets (or honestly report any miss) |
| `M8-01` | M8 | Graphics | Multi-monitor, seamless mode, 3D acceleration research track (paravirtual Vulkan first) | **Planned** | Explicit go/no-go gate report published for Linux paravirtual GPU before Windows driver work |
| `M9-01` | M9 | Automation & Labs | Loopback REST API + OpenAPI + Python client, lab topologies, strict isolation, GDB stub, snapshot fuzz hooks | **Planned** | Multi-VM lab spins up deterministically via API; GDB attaches and inspects guest physical RAM |
| `M10-01` | M10 | Release | Fuzzing report, external security review, signed MSI/`.deb`/`.rpm`, delta updater, i18n, a11y audit | **Planned** | Zero critical bugs, signed installers verified, 100–300% scaling & screen-reader audit pass |
