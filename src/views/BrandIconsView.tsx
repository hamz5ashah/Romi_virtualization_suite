import { useState } from 'react';
import {
  RomiHeartMark,
  generateRomiHeartSvgSource,
  type HeartVariant,
} from '../components/RomiHeartMark';
import { RomiIcon, VM_CONCEPT_ICONS } from '../components/RomiIcons';

const VARIANTS: Array<{ id: HeartVariant; label: string; surfaceBg: string; border: string; text: string }> = [
  { id: 'color-light', label: 'Color · Light', surfaceBg: '#FFFFFF', border: '#D4D5D8', text: '#16171A' },
  { id: 'color-dark', label: 'Color · Dark', surfaceBg: '#1E1F22', border: '#33363C', text: '#EBEBEE' },
  { id: 'mono-light', label: 'Monochrome · Light', surfaceBg: '#FFFFFF', border: '#D4D5D8', text: '#16171A' },
  { id: 'mono-dark', label: 'Monochrome · Dark', surfaceBg: '#1E1F22', border: '#33363C', text: '#EBEBEE' },
];

const SIZES = [16, 20, 24, 32, 48, 64, 128, 256] as const;

export function BrandIconsView() {
  const [variant, setVariant] = useState<HeartVariant>('color-light');
  const [iconSize, setIconSize] = useState<16 | 20 | 24>(16);
  const [copied, setCopied] = useState(false);

  const activeSpec = VARIANTS.find((v) => v.id === variant) ?? VARIANTS[0];
  const svgSource512 = generateRomiHeartSvgSource(512, variant);

  const handleDownloadSvg = () => {
    const blob = new Blob([svgSource512], { type: 'image/svg+xml;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `romi-heart-${variant}-512.svg`;
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
  };

  const handleCopySvg = async () => {
    try {
      await navigator.clipboard.writeText(svgSource512);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  };

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5" style={{ backgroundColor: 'var(--romi-bg-canvas)' }}>
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3 pb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <div>
          <h1 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            Brand Mark &amp; Custom VM Icon Grid
          </h1>
          <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
            Section 3 &amp; 10: Custom-drawn anatomical heart SVG (16–512 px, never emoji fonts) and single-stroke 1.5 px VM icons. Technical identifiers use plain ASCII <code className="font-mono-romi">romi</code>.
          </p>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={handleCopySvg}
            className="px-3 text-[12px] border rounded-[3px] whitespace-nowrap cursor-pointer"
            style={{
              height: 'var(--romi-control-h)',
              backgroundColor: 'var(--romi-bg-subtle)',
              borderColor: 'var(--romi-border-strong)',
              color: 'var(--romi-text-primary)',
            }}
          >
            {copied ? 'SVG copied' : 'Copy 512 px SVG'}
          </button>
          <button
            type="button"
            onClick={handleDownloadSvg}
            className="px-3 text-[12px] font-medium border rounded-[3px] inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
            style={{
              height: 'var(--romi-control-h)',
              backgroundColor: 'var(--romi-accent)',
              borderColor: 'var(--romi-accent)',
              color: 'var(--romi-accent-text)',
            }}
          >
            <RomiIcon name="download" size={16} />
            Export SVG ({variant})
          </button>
        </div>
      </div>

      {/* Variant Selector + 4-up preview */}
      <section className="space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            Vector Brand Mark Variants (Color, Monochrome, Light, Dark)
          </h2>
          <div className="inline-flex border rounded-[3px] overflow-hidden" style={{ borderColor: 'var(--romi-border)' }}>
            {VARIANTS.map((v) => (
              <button
                key={v.id}
                type="button"
                onClick={() => setVariant(v.id)}
                aria-pressed={variant === v.id}
                className="px-2.5 text-[12px] whitespace-nowrap cursor-pointer"
                style={{
                  height: 'var(--romi-control-h)',
                  backgroundColor: variant === v.id ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {v.label}
              </button>
            ))}
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-4 gap-3">
          {VARIANTS.map((v) => {
            const isSelected = v.id === variant;
            return (
              <button
                key={v.id}
                type="button"
                onClick={() => setVariant(v.id)}
                className="text-left p-4 border rounded-[3px] flex flex-col items-center gap-3 cursor-pointer"
                style={{
                  backgroundColor: v.surfaceBg,
                  borderColor: isSelected ? 'var(--romi-accent)' : v.border,
                  boxShadow: isSelected ? 'inset 0 0 0 1px var(--romi-accent)' : 'none',
                }}
              >
                <div className="flex items-center gap-2">
                  <span className="text-[16px] font-semibold tracking-tight" style={{ color: v.text }}>
                    Romi
                  </span>
                  <RomiHeartMark size={24} variant={v.id} />
                </div>
                <RomiHeartMark size={64} variant={v.id} />
                <span className="text-[11px] font-mono-romi" style={{ color: v.text, opacity: 0.78 }}>
                  {v.label}
                </span>
              </button>
            );
          })}
        </div>
      </section>

      {/* Size Ladder 16px - 256px (plus 512px export spec) */}
      <section
        className="border rounded-[3px] p-4"
        style={{ backgroundColor: activeSpec.surfaceBg, borderColor: 'var(--romi-border)' }}
      >
        <div className="flex items-center justify-between pb-2 mb-4 border-b" style={{ borderColor: activeSpec.border }}>
          <h2 className="text-[13px] font-semibold" style={{ color: activeSpec.text }}>
            Optical Size Ladder — {activeSpec.label} (16 px to 512 px export)
          </h2>
          <span className="text-[11px] font-mono-romi" style={{ color: activeSpec.text, opacity: 0.75 }}>
            Simplified coronary detail at &lt;= 20 px for crisp hinting
          </span>
        </div>

        <div className="flex flex-wrap items-end gap-6">
          {SIZES.map((sz) => (
            <div key={sz} className="flex flex-col items-center gap-2">
              <div
                className="flex items-center justify-center border border-dashed"
                style={{
                  width: Math.max(sz + 8, 32),
                  height: Math.max(sz + 8, 32),
                  borderColor: activeSpec.border,
                }}
              >
                <RomiHeartMark size={sz} variant={variant} />
              </div>
              <span className="text-[11px] font-mono-romi" style={{ color: activeSpec.text, opacity: 0.8 }}>
                {sz} px
              </span>
            </div>
          ))}
        </div>
      </section>

      {/* Custom Single-Stroke VM Icon Grid */}
      <section
        className="border rounded-[3px] p-4"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="flex flex-wrap items-center justify-between gap-2 pb-3 mb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
          <div>
            <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
              Custom VM Concept Icon Family (1.5 px uniform stroke)
            </h2>
            <p className="text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
              One family, one stroke weight, drawn on 16, 20, and 24 px grids. Zero emoji or mixed icon sets.
            </p>
          </div>
          <div className="inline-flex border rounded-[3px] overflow-hidden" style={{ borderColor: 'var(--romi-border)' }}>
            {([16, 20, 24] as const).map((sz) => (
              <button
                key={sz}
                type="button"
                onClick={() => setIconSize(sz)}
                aria-pressed={iconSize === sz}
                className="px-2.5 text-[11px] font-mono-romi whitespace-nowrap cursor-pointer"
                style={{
                  height: 'var(--romi-control-h)',
                  backgroundColor: iconSize === sz ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {sz} px
              </button>
            ))}
          </div>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-2">
          {VM_CONCEPT_ICONS.map((icon) => (
            <div
              key={icon.name}
              className="flex items-center gap-3 p-2.5 border rounded-[3px]"
              style={{ backgroundColor: 'var(--romi-bg-canvas)', borderColor: 'var(--romi-border)' }}
            >
              <div
                className="w-8 h-8 flex items-center justify-center border rounded-[2px] shrink-0"
                style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
              >
                <RomiIcon name={icon.name} size={iconSize} />
              </div>
              <div className="min-w-0">
                <div className="text-[12px] font-medium truncate" style={{ color: 'var(--romi-text-primary)' }}>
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
    </div>
  );
}
