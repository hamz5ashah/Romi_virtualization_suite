import { useState } from 'react';
import {
  RomiHeartMark,
  generateRomiHeartSvgSource,
  type HeartVariant,
} from '../components/RomiHeartMark';
import { RomiIcon, VM_CONCEPT_ICONS } from '../components/RomiIcons';
import { FORBIDDEN_LIST_AUDIT } from '../data/architecture';
import { HEART_PALETTES } from '../lib/tokens';

const HEART_SIZES = [16, 20, 24, 32, 48, 64] as const;

const VARIANT_KEYS: HeartVariant[] = ['color-light', 'color-dark', 'mono-light', 'mono-dark'];

export function BrandIconsView() {
  const [selectedVariant, setSelectedVariant] = useState<HeartVariant>('color-light');
  const [selectedSize, setSelectedSize] = useState<number>(64);
  const [pulseOptIn, setPulseOptIn] = useState(false);

  const handleDownloadHeartSvg = (variant: HeartVariant, size: number) => {
    const svg = generateRomiHeartSvgSource(size, variant);
    const blob = new Blob([svg], { type: 'image/svg+xml;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `romi-heart-${variant}-${size}px.svg`;
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-2 pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <div>
          <h2 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            Brand Mark & Icon Family (M0-04)
          </h2>
          <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
            Custom SVG anatomical heart mark exported to docs/design/brand/ (no emoji fonts) and single-weight 1.5 px virtualization icon set.
          </p>
        </div>

        <div className="flex items-center gap-2">
          <label
            className="inline-flex items-center gap-1.5 px-2.5 py-1 text-[12px] border rounded-[3px] cursor-pointer"
            style={{ borderColor: 'var(--romi-control-border)', color: 'var(--romi-text-primary)' }}
          >
            <input
              type="checkbox"
              checked={pulseOptIn}
              onChange={(e) => setPulseOptIn(e.target.checked)}
            />
            <span>Preview opt-in pulse (off by default)</span>
          </label>
          <button
            type="button"
            onClick={() => handleDownloadHeartSvg(selectedVariant, selectedSize)}
            className="inline-flex items-center gap-1.5 px-2.5 py-1 text-[12px] border rounded-[3px] cursor-pointer"
            style={{
              backgroundColor: 'var(--romi-bg-surface)',
              borderColor: 'var(--romi-control-border)',
              color: 'var(--romi-text-primary)',
            }}
          >
            <RomiIcon name="download" size={16} />
            <span>Download SVG ({selectedVariant}, {selectedSize} px)</span>
          </button>
        </div>
      </div>

      {/* 4 Variants grid — surfaces read from HEART_PALETTES (generated from docs/design/tokens.json) */}
      <section className="space-y-2">
        <div className="text-[12.5px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
          1. Custom Anatomical Heart Mark — Four Official Variants (docs/design/brand/)
        </div>
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-3">
          {VARIANT_KEYS.map((id) => {
            const p = HEART_PALETTES[id];
            const active = selectedVariant === id;
            return (
              <div
                key={id}
                onClick={() => setSelectedVariant(id)}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' || e.key === ' ') {
                    e.preventDefault();
                    setSelectedVariant(id);
                  }
                }}
                className="border rounded-[3px] p-3 cursor-pointer"
                style={{
                  backgroundColor: p.surfaceBg,
                  borderColor: active ? 'var(--romi-accent)' : p.surfaceBorder,
                  outline: active ? '1px solid var(--romi-accent)' : 'none',
                }}
              >
                <div className="flex items-center justify-between mb-3">
                  <span className="text-[12px] font-medium" style={{ color: p.surfaceText }}>
                    {p.label}
                  </span>
                  <span className="text-[11px] font-mono-romi opacity-75" style={{ color: p.surfaceText }}>
                    {id}.svg
                  </span>
                </div>

                <div className="flex items-end justify-between gap-2 py-2">
                  {[16, 24, 32, 64].map((sz) => (
                    <div key={sz} className="flex flex-col items-center gap-1">
                      <RomiHeartMark
                        size={sz}
                        variant={id}
                        className={pulseOptIn ? 'romi-heart-pulse' : ''}
                      />
                      <span className="text-[10px] font-mono-romi opacity-75" style={{ color: p.surfaceText }}>
                        {sz}px
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            );
          })}
        </div>
      </section>

      {/* Pixel-grid legibility strip */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b flex flex-wrap items-center justify-between gap-2"
          style={{ borderColor: 'var(--romi-border)' }}
        >
          <span className="text-[12.5px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            2. Optical Size Ladder (16 px tray icon -&gt; 512 px scalable vector)
          </span>
          <div className="flex items-center gap-1">
            {HEART_SIZES.map((sz) => (
              <button
                key={sz}
                type="button"
                onClick={() => setSelectedSize(sz)}
                className="px-2 py-0.5 text-[11px] font-mono-romi border rounded-[2px] cursor-pointer"
                style={{
                  backgroundColor: selectedSize === sz ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  borderColor: selectedSize === sz ? 'var(--romi-accent)' : 'var(--romi-control-border)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {sz}px
              </button>
            ))}
          </div>
        </div>
        <div className="p-3 flex flex-wrap items-center justify-between gap-4">
          <div className="flex items-end gap-5 flex-wrap">
            {HEART_SIZES.map((sz) => (
              <div key={sz} className="flex flex-col items-center gap-1.5">
                <div
                  className="p-2 border rounded-[2px] flex items-center justify-center"
                  style={{
                    backgroundColor: HEART_PALETTES[selectedVariant].surfaceBg,
                    borderColor: 'var(--romi-border)',
                  }}
                >
                  <RomiHeartMark size={sz} variant={selectedVariant} className={pulseOptIn ? 'romi-heart-pulse' : ''} />
                </div>
                <span className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-text-muted)' }}>
                  {sz} × {sz} · {sz <= 32 ? 'small' : 'full'}
                </span>
              </div>
            ))}
          </div>

          <div className="text-[12px] max-w-[440px] space-y-1" style={{ color: 'var(--romi-text-secondary)' }}>
            <div className="font-medium" style={{ color: 'var(--romi-text-primary)' }}>
              Optical tiers &amp; usage restraint (Section 10)
            </div>
            <div>- Small tier (16 / 24 / 32 px): simplified silhouette with thicker shapes and zero inner vessel lines, used in UI chrome, tray icons, and the About wireframe.</div>
            <div>- Detailed tier (48 / 64 / 512 px): full anatomical heart exported to docs/design/brand/romi-heart-*.svg.</div>
            <div>- Heartbeat pulse is disabled by default and strictly opt-in in Preferences.</div>
          </div>
        </div>
      </section>

      {/* 14 Virtualization Icons */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          3. Single-Family 1.5 px Stroke Icon Set (16 / 20 / 24 px)
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
          {VM_CONCEPT_ICONS.map((icon) => (
            <div
              key={icon.name}
              className="px-3 py-2.5 border-b border-r flex items-center gap-3"
              style={{ borderColor: 'var(--romi-border)' }}
            >
              <div className="flex items-center gap-1.5 shrink-0" style={{ color: 'var(--romi-text-primary)' }}>
                <RomiIcon name={icon.name} size={16} />
                <RomiIcon name={icon.name} size={20} />
              </div>
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium truncate" style={{ color: 'var(--romi-text-primary)' }}>
                  {icon.label}
                </div>
                <div className="text-[11px] truncate" style={{ color: 'var(--romi-text-muted)' }}>
                  {icon.usage}
                </div>
              </div>
            </div>
          ))}
        </div>
      </section>

      {/* Forbidden List Audit */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          4. Section 10 Forbidden-List Compliance Audit
        </div>
        <table className="w-full border-collapse text-[12px]">
          <tbody>
            {FORBIDDEN_LIST_AUDIT.map((row) => (
              <tr key={row.rule} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                <td className="px-3 py-1.5" style={{ color: 'var(--romi-text-primary)' }}>
                  {row.rule}
                </td>
                <td className="px-3 py-1.5 text-right whitespace-nowrap" style={{ color: 'var(--romi-status-done)' }}>
                  <span className="inline-flex items-center gap-1">
                    <RomiIcon name="status-done" size={16} />
                    <span>{row.status}</span>
                  </span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
}
