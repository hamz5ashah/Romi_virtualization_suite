import { useState } from 'react';
import { RomiIcon } from '../components/RomiIcons';
import {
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

export function TokensView({
  theme,
  density,
  onChangeTheme,
  onChangeDensity,
}: TokensViewProps) {
  const [sampleAffinity, setSampleAffinity] = useState('0-35');
  const [taskCancelled, setTaskCancelled] = useState(false);

  const contrastRows = auditThemeContrast(theme);
  const palette = THEME_PALETTES[theme];
  const affinityInvalid = /3[2-9]|[4-9]\d/.test(sampleAffinity);

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5" style={{ backgroundColor: 'var(--romi-bg-canvas)' }}>
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3 pb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <div>
          <h1 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            Design Tokens &amp; Component Inventory
          </h1>
          <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
            Live reflection of <code className="font-mono-romi">docs/design/tokens.json</code> — 4 px base grid, 2–4 px radii, 1 px hairline borders, WCAG AA verified contrast.
          </p>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <div className="inline-flex border rounded-[3px] overflow-hidden" style={{ borderColor: 'var(--romi-border)' }}>
            {(['light', 'dark', 'high-contrast'] as const).map((m) => (
              <button
                key={m}
                type="button"
                onClick={() => onChangeTheme(m)}
                aria-pressed={theme === m}
                className="px-2.5 text-[12px] whitespace-nowrap cursor-pointer"
                style={{
                  height: 'var(--romi-control-h)',
                  backgroundColor: theme === m ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {THEME_PALETTES[m].name}
              </button>
            ))}
          </div>

          <div className="inline-flex border rounded-[3px] overflow-hidden" style={{ borderColor: 'var(--romi-border)' }}>
            {(['comfortable', 'compact'] as const).map((d) => (
              <button
                key={d}
                type="button"
                onClick={() => onChangeDensity(d)}
                aria-pressed={density === d}
                className="px-2.5 text-[12px] whitespace-nowrap cursor-pointer"
                style={{
                  height: 'var(--romi-control-h)',
                  backgroundColor: density === d ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {d === 'comfortable' ? 'Comfortable (28 px)' : 'Compact (24 px)'}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* WCAG AA Contrast Verification Table */}
      <section
        className="border rounded-[3px] p-4"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="flex items-center justify-between pb-2 mb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
          <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            WCAG AA Contrast Audit — {palette.name} Theme
          </h2>
          <span className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-status-done)' }}>
            {contrastRows.filter((r) => r.passes).length} / {contrastRows.length} pairs &gt;= 4.5:1
          </span>
        </div>

        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[12px]">
            <thead>
              <tr className="border-b text-left text-[11px]" style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-secondary)' }}>
                <th className="py-1.5 pr-3 font-semibold">Token Pair</th>
                <th className="py-1.5 px-3 font-semibold">Foreground</th>
                <th className="py-1.5 px-3 font-semibold">Background</th>
                <th className="py-1.5 px-3 font-semibold">Sample</th>
                <th className="py-1.5 px-3 font-semibold text-right">Ratio</th>
                <th className="py-1.5 pl-3 font-semibold text-right">WCAG AA</th>
              </tr>
            </thead>
            <tbody>
              {contrastRows.map((row) => (
                <tr key={row.pair} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="py-1.5 pr-3" style={{ color: 'var(--romi-text-primary)' }}>{row.pair}</td>
                  <td className="py-1.5 px-3 font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>
                    <span className="inline-block w-3 h-3 border align-middle mr-1.5 rounded-[2px]" style={{ backgroundColor: row.fg, borderColor: 'var(--romi-border-strong)' }} />
                    {row.fg}
                  </td>
                  <td className="py-1.5 px-3 font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>
                    <span className="inline-block w-3 h-3 border align-middle mr-1.5 rounded-[2px]" style={{ backgroundColor: row.bg, borderColor: 'var(--romi-border-strong)' }} />
                    {row.bg}
                  </td>
                  <td className="py-1.5 px-3">
                    <span
                      className="inline-block px-2 py-0.5 text-[11px] rounded-[2px] border"
                      style={{ color: row.fg, backgroundColor: row.bg, borderColor: 'var(--romi-border)' }}
                    >
                      Aa 123
                    </span>
                  </td>
                  <td className="py-1.5 px-3 text-right font-mono-romi tabular-nums" style={{ color: 'var(--romi-text-primary)' }}>
                    {row.ratio.toFixed(2)}:1
                  </td>
                  <td className="py-1.5 pl-3 text-right font-mono-romi text-[11px]" style={{ color: row.passes ? 'var(--romi-status-done)' : 'var(--romi-status-blocked)' }}>
                    <span className="inline-flex items-center gap-1 justify-end">
                      <RomiIcon name={row.passes ? 'status-done' : 'status-blocked'} size={16} />
                      {row.passes ? 'Pass' : 'Fail'}
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      {/* Spacing + Typography Scales */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <section
          className="border rounded-[3px] p-4"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <h2 className="text-[13px] font-semibold pb-2 mb-3 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
            4 px Base Spacing Scale
          </h2>
          <table className="w-full border-collapse text-[12px]">
            <tbody>
              {SPACING_TOKENS.map((s) => (
                <tr key={s.token} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="py-1.5 pr-3 font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-primary)' }}>{s.token}</td>
                  <td className="py-1.5 px-2 font-mono-romi text-[11px] text-right tabular-nums" style={{ color: 'var(--romi-text-secondary)' }}>{s.px} px</td>
                  <td className="py-1.5 px-3 w-24">
                    <div className="h-2.5 rounded-[1px]" style={{ width: `${s.px * 2}px`, backgroundColor: 'var(--romi-accent)' }} />
                  </td>
                  <td className="py-1.5 pl-2 text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>{s.role}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>

        <section
          className="border rounded-[3px] p-4"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <h2 className="text-[13px] font-semibold pb-2 mb-3 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
            Typography Scale (No Display-Size Type)
          </h2>
          <table className="w-full border-collapse text-[12px]">
            <tbody>
              {TYPE_TOKENS.map((t) => (
                <tr key={t.token} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="py-1.5 pr-3 font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-primary)' }}>{t.token}</td>
                  <td className="py-1.5 px-2 font-mono-romi text-[11px] tabular-nums" style={{ color: 'var(--romi-text-secondary)' }}>{t.size} / {t.weight}</td>
                  <td className="py-1.5 pl-2 text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>{t.role}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      </div>

      {/* Live Component Inventory */}
      <section
        className="border rounded-[3px] p-4 space-y-4"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
          <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            Interactive Desktop Component Inventory ({density === 'compact' ? '24 px Compact' : '28 px Comfortable'})
          </h2>
          <p className="text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
            Control specimens matching Section 10: 2–4 px radius, 1 px borders, status paired with icon + text, explicit destructive labels.
          </p>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          {/* Buttons & Statuses */}
          <div className="space-y-3 p-3 border rounded-[3px]" style={{ backgroundColor: 'var(--romi-bg-canvas)', borderColor: 'var(--romi-border)' }}>
            <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>
              Buttons &amp; State Indicators (Icon + Text Always Paired)
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                className="px-3 text-[12px] font-medium border rounded-[3px] inline-flex items-center gap-1.5"
                style={{ height: 'var(--romi-control-h)', backgroundColor: 'var(--romi-accent)', borderColor: 'var(--romi-accent)', color: 'var(--romi-accent-text)' }}
              >
                <RomiIcon name="power-on" size={16} />
                Power on
              </button>
              <button
                type="button"
                className="px-3 text-[12px] border rounded-[3px] inline-flex items-center gap-1.5"
                style={{ height: 'var(--romi-control-h)', backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border-strong)', color: 'var(--romi-text-primary)' }}
              >
                <RomiIcon name="snapshot" size={16} />
                Take snapshot
              </button>
              <button
                type="button"
                className="px-3 text-[12px] border rounded-[3px] inline-flex items-center gap-1.5"
                style={{ height: 'var(--romi-control-h)', backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-status-blocked)', color: 'var(--romi-status-blocked)' }}
              >
                <RomiIcon name="power-off" size={16} />
                Force power off (destructive)
              </button>
            </div>

            <div className="flex flex-wrap items-center gap-4 pt-1 text-[12px]">
              <span className="inline-flex items-center gap-1.5" style={{ color: 'var(--romi-status-done)' }}>
                <RomiIcon name="status-done" size={16} />
                Running
              </span>
              <span className="inline-flex items-center gap-1.5" style={{ color: 'var(--romi-status-progress)' }}>
                <RomiIcon name="restart-req" size={16} />
                Restart required
              </span>
              <span className="inline-flex items-center gap-1.5" style={{ color: 'var(--romi-status-blocked)' }}>
                <RomiIcon name="status-blocked" size={16} />
                Blocked
              </span>
              <span className="inline-flex items-center gap-1.5" style={{ color: 'var(--romi-status-planned)' }}>
                <RomiIcon name="status-planned" size={16} />
                Powered off
              </span>
            </div>
          </div>

          {/* Inline Validation & Cancellable Task */}
          <div className="space-y-3 p-3 border rounded-[3px]" style={{ backgroundColor: 'var(--romi-bg-canvas)', borderColor: 'var(--romi-border)' }}>
            <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>
              Inline Validation (What / Why / What to do) &amp; Cancellable Task Row
            </div>
            <div className="flex flex-col gap-1">
              <div className="flex items-center justify-between">
                <label htmlFor="specimen-affinity" className="text-[12px]" style={{ color: 'var(--romi-text-primary)' }}>
                  CPU Affinity Mask (valid host range: 0–31)
                </label>
                <button
                  type="button"
                  onClick={() => setSampleAffinity('0-7')}
                  className="text-[11px] underline cursor-pointer"
                  style={{ color: 'var(--romi-accent-subtle-text)' }}
                >
                  Reset to valid (0-7)
                </button>
              </div>
              <input
                id="specimen-affinity"
                type="text"
                value={sampleAffinity}
                onChange={(e) => setSampleAffinity(e.target.value)}
                className="px-2.5 text-[12px] font-mono-romi border rounded-[3px]"
                style={{
                  height: 'var(--romi-control-h)',
                  backgroundColor: 'var(--romi-bg-surface)',
                  borderColor: affinityInvalid ? 'var(--romi-status-blocked)' : 'var(--romi-border-strong)',
                  color: 'var(--romi-text-primary)',
                }}
              />
              {affinityInvalid ? (
                <div
                  className="p-2 text-[11px] border rounded-[2px]"
                  style={{ backgroundColor: 'var(--romi-bg-selected)', borderColor: 'var(--romi-status-blocked)', color: 'var(--romi-text-primary)' }}
                >
                  <strong>Affinity rejected:</strong> core index exceeds host logical CPU count (32). Enter values between 0 and 31 or reset.
                </div>
              ) : (
                <div className="text-[11px]" style={{ color: 'var(--romi-status-done)' }}>
                  Affinity valid: pinned within host logical cores 0–31.
                </div>
              )}
            </div>

            <div
              className="flex items-center justify-between gap-2 px-2.5 py-1.5 border rounded-[2px]"
              style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
            >
              <div className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-text-primary)' }}>
                {taskCancelled
                  ? 'Task cancelled: Export ubuntu-24.04-dev.romipkg (0 B retained)'
                  : 'Exporting ubuntu-24.04-dev.romipkg · zstd cluster 412 / 1,024'}
              </div>
              <button
                type="button"
                onClick={() => setTaskCancelled((v) => !v)}
                className="px-2 py-0.5 text-[11px] border rounded-[2px] whitespace-nowrap cursor-pointer"
                style={{ borderColor: 'var(--romi-border-strong)', color: 'var(--romi-text-primary)' }}
              >
                {taskCancelled ? 'Restart demo task' : 'Cancel'}
              </button>
            </div>
          </div>
        </div>
      </section>
    </div>
  );
}
