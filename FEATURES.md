# Romi — Milestone Feature Matrix (M0–M10)

Every status in this matrix follows Charter Rule 2:
- Documentation deliverables are marked **Written** (never "tested").
- Tested code and generated assets are marked **Done (tested)**.
- Items awaiting owner approval (`M0-06`) or first native CI execution (`M0-07`) are marked **In progress**.
- Items requiring native Rust, `/dev/kvm`, Windows WHP, or Qt 6 are marked **Blocked** in this gVisor container.

| ID | Milestone | Area | Deliverable | Status | Acceptance Gate |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `M0-01` | M0 | Governance | Verbatim `CHARTER.md`, `STATUS.md`, `FEATURES.md`, `SECURITY.md`, empty `about.toml` | **Written** | All root files exist on disk; `about.toml` empty-field parser behavior unit-tested via `npm test` |
| `M0-02` | M0 | Architecture | `docs/adr/ADR-0001..0008.md` (incl. Windows lazy restore & KVM/WHP FFI strategy) | **Written** | All 8 ADR Markdown files exist in `docs/adr/` with context, decision, alternatives, and security impact |
| `M0-03` | M0 | Security | Threat Model v1 (`docs/threat-model/v1.md`) | **Written** | `docs/threat-model/v1.md` documents hostile-guest surfaces, Linux/Windows sandbox matrices, and fuzz plan |
| `M0-04` | M0 | Brand & Icons | Custom SVG Romi heart mark (`docs/design/brand/`) & 14 VM icons | **Done (tested)** | 8 standalone SVG variants (detailed + small) exported, valid XML, zero emoji glyphs, zero hardcoded hex in components |
| `M0-05` | M0 | Design System | `docs/design/tokens.json` -> generated CSS/TS tokens (`controlBorder >= 3:1`, system fonts) & `docs/design/component-inventory.md` | **Done (tested)** | `npm run generate:tokens` + `npm test` pass WCAG AA 4.5:1 text & WCAG 1.4.11 3.0:1 `controlBorder` across all 3 themes |
| `M0-06` | M0 | Wireframes | 8 standalone annotated SVG wireframes (`docs/design/wireframes/01..08.svg`) + `tools/design-studio/` | **In progress** | All 8 standalone SVGs exported and valid XML; remains **In progress** until owner approves all 8 screens |
| `M0-07` | M0 | Supply Chain | `docs/third-party.md`, `tools/deny.toml`, SHA-pinned `.github/workflows/ci.yml`, `virt-probe.yml` | **Done (tested)** | Verified green in **CI run `48478584852`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48478584852`; prior run #5, commit `25b3d49`) (`cargo-deny`, `cargo-audit`, CycloneDX SBOM) |
| `M0-08` | M0 | Hypervisor Core | Cargo workspace & `crates/romi-hv` (`Hypervisor` trait, typed exits, `#![forbid(unsafe_code)]` safe core, conformance suite + `#[cfg(test)]` mock) | **Done (tested)** | Green on both `ubuntu-24.04` & `windows-2025` in **CI run `48478584852`** (`https://github.com/hamz5ashah/Romi_virtualization_suite/actions/runs/48478584852`; prior run #5, commit `25b3d49`). Test-only mock is **not** a backend |
| `M0-09` | M0 | Hypervisor Linux | KVM backend booting tiny real-mode guest writing `"OK\n"` to COM1 (`0x3F8`) | **In progress** | Prior run `48307294230` ran before `GUEST OUTPUT: "OK\n"` logging was added. Becomes **Done (tested)** when the pasted Linux log lines from **CI run `48478584852`** include `GUEST OUTPUT: "OK\n"` and `1 passed` |
| `M0-10` | M0 | Hypervisor Windows | WHP backend running identical serial-port guest (`"OK\n"` to COM1) on Windows 10/11 | **In progress** | Prior run `48472588039` (`cc7877d`) ran before `ROMI_REQUIRE_HV=1` and `GUEST OUTPUT: "OK\n"` enforcement. Becomes **Done (tested)** when the pasted Windows log lines from **CI run `48478584852`** include the diagnostic AND `GUEST OUTPUT: "OK\n"` and `1 passed` |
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
