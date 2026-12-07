import { RomiIcon } from '../components/RomiIcons';
import {
  FONT_STACKS,
  SPACING_TOKENS,
  THEME_PALETTES,
  TYPE_TOKENS,
  auditThemeContrast,
  type DensityMode,
  type ThemeMode,
} from '../lib/tokens';

interface TokensViewProps {
  theme: ThemeMode;
  density: DensityMode;
  onChangeTheme: (t: ThemeMode) => void;
  onChangeDensity: (d: DensityMode) => void;
}

const COLOR_ROWS: Array<{
  key: keyof (typeof THEME_PALETTES)['light'];
  cssVar: string;
  role: string;
}> = [
  { key: 'bgCanvas', cssVar: '--romi-bg-canvas', role: 'Window canvas & workspace backdrop' },
  { key: 'bgSurface', cssVar: '--romi-bg-surface', role: 'Panels, tables, forms, dialogs' },
  { key: 'bgSubtle', cssVar: '--romi-bg-subtle', role: 'Table headers, toolbar & footer bands' },
  { key: 'bgElevated', cssVar: '--romi-bg-elevated', role: 'Dialogs & command palette surface' },
  { key: 'bgSelected', cssVar: '--romi-bg-selected', role: 'Active row, selected tab, list selection' },
  { key: 'bgHover', cssVar: '--romi-bg-hover', role: 'Pointer hover surface tint' },
  { key: 'border', cssVar: '--romi-border', role: '1 px structural hairline divider' },
  { key: 'controlBorder', cssVar: '--romi-control-border', role: 'Interactive control border (>= 3.0:1 WCAG 1.4.11)' },
  { key: 'borderFocus', cssVar: '--romi-border-focus', role: '2 px keyboard focus ring' },
  { key: 'textPrimary', cssVar: '--romi-text-primary', role: 'Primary labels, values, table cells' },
  { key: 'textSecondary', cssVar: '--romi-text-secondary', role: 'Descriptions, column headings' },
  { key: 'textMuted', cssVar: '--romi-text-muted', role: 'Shortcuts, metadata, timestamps' },
  { key: 'accent', cssVar: '--romi-accent', role: 'Deep anatomical-red primary accent' },
  { key: 'accentHover', cssVar: '--romi-accent-hover', role: 'Primary accent hover fill' },
  { key: 'accentSubtleText', cssVar: '--romi-accent-subtle-text', role: 'Inline crimson emphasis text' },
  { key: 'statusDone', cssVar: '--romi-status-done', role: 'Running / Done / Passed (with glyph + text)' },
  { key: 'statusProgress', cssVar: '--romi-status-progress', role: 'Suspended / In progress / Restart required' },
  { key: 'statusBlocked', cssVar: '--romi-status-blocked', role: 'Error / Blocked / Validation fault' },
  { key: 'consoleBg', cssVar: '--romi-console-bg', role: 'Guest framebuffer & serial terminal surface' },
  { key: 'consoleText', cssVar: '--romi-console-text', role: 'Guest serial terminal primary text' },
];

export function TokensView({ theme, density, onChangeTheme, onChangeDensity }: TokensViewProps) {
  const palette = THEME_PALETTES[theme];
  const contrastAudit = auditThemeContrast(theme);
  const allPass = contrastAudit.every((r) => r.passes);

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-2 pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <div>
          <h2 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            Design Tokens & Accessibility Audit (M0-05)
          </h2>
          <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
            Generated directly from docs/design/tokens.json into CSS and TypeScript. System fonts only; zero external font requests.
          </p>
        </div>

        <div className="flex items-center gap-2 flex-wrap">
          <div
            className="inline-flex border rounded-[3px] overflow-hidden"
            style={{ borderColor: 'var(--romi-control-border)' }}
            role="group"
            aria-label="Theme switcher"
          >
            {(['light', 'dark', 'high-contrast'] as ThemeMode[]).map((m) => (
              <button
                key={m}
                type="button"
                onClick={() => onChangeTheme(m)}
                className="px-2.5 py-1 text-[12px] cursor-pointer border-r last:border-r-0"
                style={{
                  borderColor: 'var(--romi-border)',
                  backgroundColor: theme === m ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {THEME_PALETTES[m].name}
              </button>
            ))}
          </div>

          <div
            className="inline-flex border rounded-[3px] overflow-hidden"
            style={{ borderColor: 'var(--romi-control-border)' }}
            role="group"
            aria-label="Density switcher"
          >
            {(['comfortable', 'compact'] as DensityMode[]).map((d) => (
              <button
                key={d}
                type="button"
                onClick={() => onChangeDensity(d)}
                className="px-2.5 py-1 text-[12px] cursor-pointer border-r last:border-r-0 capitalize"
                style={{
                  borderColor: 'var(--romi-border)',
                  backgroundColor: density === d ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {d}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* WCAG Contrast Verification Table */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b flex items-center justify-between"
          style={{ borderColor: 'var(--romi-border)' }}
        >
          <span className="text-[12.5px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            1. Live Contrast Audit — {palette.name} Theme (WCAG AA 4.5:1 Text & 3.0:1 Control Borders)
          </span>
          <span
            className="inline-flex items-center gap-1 text-[12px]"
            style={{ color: allPass ? 'var(--romi-status-done)' : 'var(--romi-status-blocked)' }}
          >
            <RomiIcon name={allPass ? 'status-done' : 'status-blocked'} size={16} />
            <span>{allPass ? 'All pairs pass' : 'Contrast violation'}</span>
          </span>
        </div>

        <table className="w-full border-collapse text-[12px]">
          <thead>
            <tr style={{ backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Token Pair</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Standard</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Foreground</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Background</th>
              <th className="text-right font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Ratio</th>
              <th className="text-right font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Result</th>
            </tr>
          </thead>
          <tbody>
            {contrastAudit.map((row) => (
              <tr key={row.pair} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                <td className="px-3 py-1.5" style={{ color: 'var(--romi-text-primary)' }}>{row.pair}</td>
                <td className="px-3 py-1.5 text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>{row.standard}</td>
                <td className="px-3 py-1.5 font-mono-romi">
                  <span className="inline-flex items-center gap-1.5">
                    <span className="w-3 h-3 border inline-block" style={{ backgroundColor: row.fg, borderColor: 'var(--romi-control-border)' }} />
                    <span>{row.fg}</span>
                  </span>
                </td>
                <td className="px-3 py-1.5 font-mono-romi">
                  <span className="inline-flex items-center gap-1.5">
                    <span className="w-3 h-3 border inline-block" style={{ backgroundColor: row.bg, borderColor: 'var(--romi-control-border)' }} />
                    <span>{row.bg}</span>
                  </span>
                </td>
                <td className="px-3 py-1.5 text-right font-mono-romi" style={{ color: 'var(--romi-text-primary)' }}>
                  {row.ratio.toFixed(2)}:1
                </td>
                <td
                  className="px-3 py-1.5 text-right"
                  style={{ color: row.passes ? 'var(--romi-status-done)' : 'var(--romi-status-blocked)' }}
                >
                  {row.passes ? 'PASS' : 'FAIL'}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      {/* Color Token Table */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          2. Semantic Color Tokens (Light / Dark / High Contrast)
        </div>
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[12px]">
            <thead>
              <tr style={{ backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>CSS Variable</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Light</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Dark</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>High Contrast</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Role</th>
              </tr>
            </thead>
            <tbody>
              {COLOR_ROWS.map((row) => (
                <tr key={row.cssVar} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="px-3 py-1.5 font-mono-romi" style={{ color: 'var(--romi-text-primary)' }}>{row.cssVar}</td>
                  {(['light', 'dark', 'high-contrast'] as ThemeMode[]).map((m) => {
                    const hex = THEME_PALETTES[m][row.key];
                    return (
                      <td key={m} className="px-3 py-1.5 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-secondary)' }}>
                        <span className="inline-flex items-center gap-1.5">
                          <span className="w-3 h-3 border inline-block" style={{ backgroundColor: hex, borderColor: 'var(--romi-control-border)' }} />
                          <span>{hex}</span>
                        </span>
                      </td>
                    );
                  })}
                  <td className="px-3 py-1.5" style={{ color: 'var(--romi-text-secondary)' }}>{row.role}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      {/* Typography, System Font Stacks & Spacing */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <section
          className="border rounded-[3px]"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div
            className="px-3 py-2 border-b text-[12.5px] font-semibold"
            style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
          >
            3. Type Scale & System Font Stacks (Zero Web Fonts)
          </div>
          <div className="px-3 py-2 border-b space-y-1 text-[11px]" style={{ borderColor: 'var(--romi-border)', backgroundColor: 'var(--romi-bg-subtle)' }}>
            <div style={{ color: 'var(--romi-text-secondary)' }}>
              <span className="font-semibold" style={{ color: 'var(--romi-text-primary)' }}>UI Stack:</span>{' '}
              <span className="font-mono-romi">{FONT_STACKS.ui}</span>
            </div>
            <div style={{ color: 'var(--romi-text-secondary)' }}>
              <span className="font-semibold" style={{ color: 'var(--romi-text-primary)' }}>Mono Stack:</span>{' '}
              <span className="font-mono-romi">{FONT_STACKS.mono}</span>
            </div>
          </div>
          <table className="w-full border-collapse text-[12px]">
            <tbody>
              {TYPE_TOKENS.map((t) => (
                <tr key={t.token} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="px-3 py-1.5 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-primary)' }}>
                    {t.token}
                  </td>
                  <td className="px-3 py-1.5 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-muted)' }}>
                    {t.size} / {t.weight}
                  </td>
                  <td className="px-3 py-1.5" style={{ color: 'var(--romi-text-secondary)' }}>
                    {t.role}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>

        <section
          className="border rounded-[3px]"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div
            className="px-3 py-2 border-b text-[12.5px] font-semibold"
            style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
          >
            4. Spacing, Radii (2–4 px) & Motion (80–150 ms)
          </div>
          <table className="w-full border-collapse text-[12px]">
            <tbody>
              {SPACING_TOKENS.map((s) => (
                <tr key={s.token} className="border-b" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="px-3 py-1.5 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-primary)' }}>
                    {s.token}
                  </td>
                  <td className="px-3 py-1.5 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-muted)' }}>
                    {s.px} px
                  </td>
                  <td className="px-3 py-1.5" style={{ color: 'var(--romi-text-secondary)' }}>
                    {s.role}
                  </td>
                </tr>
              ))}
              <tr>
                <td className="px-3 py-1.5 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-primary)' }}>
                  density
                </td>
                <td className="px-3 py-1.5 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-muted)' }}>
                  24 / 28 px
                </td>
                <td className="px-3 py-1.5" style={{ color: 'var(--romi-text-secondary)' }}>
                  Compact vs. Comfortable control height; radii 2–4 px; ease-out 80–150 ms.
                </td>
              </tr>
            </tbody>
          </table>
        </section>
      </div>
    </div>
  );
}
