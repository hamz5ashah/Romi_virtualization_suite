# ADR-0005: Qt 6 Widgets (C++17) Desktop UI Boundary & Wireframe Gate

- **Status**: Accepted (M0)
- **Date**: December 2026
- **Owner**: Syed Hamza Ali Shah

## Context

Romi requires a dense, calm, keyboard-first native desktop interface on Windows and Linux (cold start `< 1.5 s`, main thread never blocked `> 16 ms`, native menus/fonts/file dialogs, 100–300% DPI scaling, UI Automation & AT-SPI accessibility). Electron and web-view shells are explicitly prohibited by the charter.

## Decision

Implement the production desktop GUI in `ui/` using **Qt 6 Widgets (C++17)**, dynamically linking LGPLv3 modules only (`Core`, `Gui`, `Widgets`, `Network`), with custom-painted components for snapshot DAGs, performance graphs, and GPU-accelerated console presentation.

Enforce a mandatory M0 wireframe approval gate: all 8 annotated SVG wireframes (`docs/design/wireframes/01..08`), design tokens (`docs/design/tokens.json`), and component inventory (`docs/design/component-inventory.md`) must be approved by the owner before building Qt 6 production screens in M2.

## Alternatives Considered

- **Electron / Tauri web-view shell**: Rejected by Charter Sections 5 and 10.
- **Separate WinUI 3 + GTK 4 frontends**: Rejected due to duplicated maintenance and cross-OS behavior drift.

## Security Impact

`romi` is an unprivileged IPC client with read-only access to shared display surfaces and zero direct guest memory mapping.

## Consequences

- `docs/design/tokens.json` serves as the single source of truth for palette, contrast (`>= 4.5:1` text, `>= 3.0:1` control borders), spacing, and typography across both the M0 review tool (`tools/design-studio/`) and the Qt 6 theme generator.
