# Romi — Feature Matrix (`FEATURES.md`)

Statuses strictly limited to: `Done (tested)`, `In progress`, `Planned`, `Blocked`.

| Area | Feature | Milestone | Status | Notes |
| --- | --- | --- | --- | --- |
| Foundation | Charter, ADRs (0001–0006), Threat Model v1, Dependency Policy | M0 | Done (tested) | Verified in repository and M0 Workbench |
| Foundation | Custom SVG Romi heart mark (16–512 px, 4 variants) & VM icon grid | M0 | Done (tested) | Pure SVG source; zero emoji dependencies |
| Foundation | Design tokens (Light / Dark / High-Contrast, Compact / Comfortable) | M0 | Done (tested) | WCAG AA contrast ratios unit-tested |
| Foundation | 8 Annotated SVG Wireframes + Section 10 Forbidden-List Audit | M0 | Done (tested) | Held at approval gate before screen build |
| Foundation | `Hypervisor` trait + KVM & WHP serial-guest conformance test | M0 | Blocked | Requires native Linux (`/dev/kvm`) and Windows (WHP) hosts with Rust |
| Virtual Hardware | Memory map, APIC/IOAPIC, HPET/RTC, 16550 serial, PCIe, direct Linux boot | M1 | Planned | Depends on M0 `romi-hv` |
| Desktop & IO | UEFI (EDK II), framebuffer, xHCI HID, AHCI CD-ROM, NVMe, e1000e + NAT, Qt shell | M2 | Planned | Qt shell gated on wireframe approval |
| Windows & Disk | Secure Boot, vTPM 2.0, Windows 10/11 inbox boot, `.rvd` v1 + snapshots | M3 | Planned | Requires EDK II + TPM 2.0 ref |
| Guest Tools | Linux & Windows agents, clipboard, resize, time sync, shared folders, Easy Install | M4 | Planned | Shared-folder ADR due in M4 |
| Networking | Virtual Network Editor, bridged mode (TAP / signed NDIS), capture, conditioning, USB, audio | M5 | Planned | Windows NDIS driver requires EV + attestation signing |
| Snapshots & Clones | Snapshot Manager, linked & instant clones, lazy resume, AES-256-XTS encryption, `.romipkg`, disk import | M6 | Planned | Public format specs only |
| Performance | Virtio paravirtual devices, ballooning, io_uring/IOCP, multi-queue I/O, `romi-bench` | M7 | Planned | Measured against unmodified Workstation Pro |
| Graphics | Multi-monitor, seamless mode, 3D acceleration research track (go/no-go gates) | M8 | Planned | Linux paravirtual Vulkan first |
| Pro & Research | REST API + OpenAPI + Python client, lab topologies, GDB stub, memory dump, snapshot fuzz hooks | M9 | Planned | Strict isolation profile |
| Release | Fuzzing report, external security audit, signed MSI/.deb/.rpm, updater, i18n, a11y audit | M10 | Planned | Public beta release |
