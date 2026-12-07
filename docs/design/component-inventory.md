# Romi Design System — Component Inventory (M0)

Source of truth for tokens: `docs/design/tokens.json`
Generated outputs: `tools/design-studio/src/generated/tokens.css` and `tools/design-studio/src/generated/tokens.ts`

## Principles

- 4 px base spacing grid (`4, 8, 12, 16, 24, 32`).
- Control heights: `28 px` (Comfortable default), `24 px` (Compact).
- Corner radii: `2–4 px`. Structure comes from `1 px` borders and surface tone steps.
- Non-text control borders (`controlBorder`) maintain `>= 3.0:1` contrast against both `bgSurface` and `bgCanvas` across Light, Dark, and High-Contrast themes.
- All text pairs maintain `>= 4.5:1` contrast (WCAG AA).
- Status signals always pair a 1.5 px uniform-stroke custom icon with explicit text — never color alone.

## Core Desktop Components

1. **Menu Bar**: Native OS menu bar (`File`, `Edit`, `View`, `VM`, `Tools`, `Window`, `Help`) with accelerators (`24 px`).
2. **Compact Toolbar**: `28 px` height (`24 px` compact), `16 px` single-stroke VM icons (Power On, Suspend, Power Off, Snapshot, Full Screen, Send Keys, Settings).
3. **Library Tree**: Search/filter input, Favorites, Folders, VM rows showing name + paired power-state glyph/text (`Running`, `Suspended`, `Powered off`).
4. **Data Table**: Plain dense rows (tabular numerals, right-aligned numbers, `1 px` row dividers, zero rounded card wrappers).
5. **Buttons**: Primary (crimson accent), Secondary (surface + `controlBorder`), Destructive (explicit text + icon + `statusBlocked` border, never red fill alone).
6. **Form Field + Inline Validation**: Label, input with `controlBorder` (`statusBlocked` on error), per-setting reset link, inline error message stating what happened, why, and what to do.
7. **Restart-Required Marker**: Warning triangle icon paired with `"Restart required"` text.
8. **Cancellable Task Row**: Monospace progress summary + explicit `Cancel` button.
9. **Command Palette (`Ctrl+Shift+P`)**: Keyboard-first modal (`ArrowUp`, `ArrowDown`, `Enter`, `Escape`) with category + command label + shortcut.
10. **About Window (Section 4)**: Small vector Romi heart mark, initials monogram or supplied photo, exact fixed developer text, plain optional `about.toml` lines (omitted when empty), copyright footer.
