# `ui/` — Romi Native Desktop Shell (Qt 6 Widgets, C++17)

Status: **Held at M0-06 wireframe approval gate** (scheduled for `M2-01`).

## Open Stub Marker

- `STUB(romi):qt6-shell` — No Qt 6 screens or widgets will be implemented until Syed Hamza Ali Shah explicitly approves all 8 wireframes in `docs/design/wireframes/01..08.svg` (Charter Section 10 & `ADR-0005`).

## Boundary Rules (`ADR-0005`)

- Built with Qt 6 Widgets (C++17, LGPLv3 dynamically linked). No Electron, Tauri, or web-view shell.
- Consumes design tokens generated from `docs/design/tokens.json` and vector assets from `docs/design/brand/`.
- Communicates exclusively with `romid` over the versioned local IPC protocol (`ADR-0004`) and receives read-only shared framebuffer handles from `romi-vmm`.
- Never blocks the UI thread for more than 16 ms; cold start target < 1.5 s.
