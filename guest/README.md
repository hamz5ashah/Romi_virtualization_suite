# `guest/` — Romi Guest Tools & Paravirtual Drivers

Status: **Planned (`M4` & `M7`)**.

## Planned Structure

- `guest/linux-agent/` — Unprivileged Linux guest agent (`M4`): clipboard sync (opt-in), dynamic display resize, time sync, guest IP/hostname reporting, and shared folders.
- `guest/windows-agent/` — Windows guest service (`M4`) with identical opt-in capability gating.
- `guest/drivers-windows/` — Paravirtual Virtio storage/network and IddCx display drivers (`M7–M8`), gated on test-signing CI first and EV + Microsoft attestation signing in `M10`.
- `guest/packaging/` — Guest ISO builder and Linux `.deb`/`.rpm` agent packages.

Phase 1 (`M1–M3`) boots unmodified Linux and Windows 10/11 guests using inbox OS drivers only (NVMe, AHCI, e1000e, xHCI, UEFI GOP).
