import { useState } from 'react';
import { WireframeSvg, getWireframeCallouts } from '../components/WireframeSvg';
import { RomiIcon } from '../components/RomiIcons';
import { FORBIDDEN_LIST_AUDIT } from '../data/architecture';
import {
  WIREFRAME_SPECS,
  type ApprovalState,
  type WireframeApproval,
} from '../lib/status';
import type { ThemeMode } from '../lib/tokens';

interface WireframesViewProps {
  theme: ThemeMode;
  selectedId: string;
  onSelectId: (id: string) => void;
  approvals: Record<string, WireframeApproval>;
  onUpdateApproval: (id: string, state: ApprovalState, note: string) => void;
}

export function WireframesView({
  theme,
  selectedId,
  onSelectId,
  approvals,
  onUpdateApproval,
}: WireframesViewProps) {
  const [showAnnotations, setShowAnnotations] = useState(true);
  const [showGrid, setShowGrid] = useState(false);
  const [zoom, setZoom] = useState<100 | 125 | 150>(100);
  const [showAudit, setShowAudit] = useState(false);

  const spec = WIREFRAME_SPECS.find((w) => w.id === selectedId) ?? WIREFRAME_SPECS[0];
  const currentApproval: WireframeApproval = approvals[spec.id] ?? { state: 'pending', note: '' };
  const callouts = getWireframeCallouts(spec.id);

  const renderStateGlyph = (state: ApprovalState) => {
    if (state === 'approved') {
      return (
        <span className="inline-flex items-center gap-1 text-[11px] font-mono-romi" style={{ color: 'var(--romi-status-done)' }}>
          <RomiIcon name="status-done" size={16} />
          Approved
        </span>
      );
    }
    if (state === 'revision') {
      return (
        <span className="inline-flex items-center gap-1 text-[11px] font-mono-romi" style={{ color: 'var(--romi-status-progress)' }}>
          <RomiIcon name="status-progress" size={16} />
          Needs revision
        </span>
      );
    }
    return (
      <span className="inline-flex items-center gap-1 text-[11px] font-mono-romi" style={{ color: 'var(--romi-status-planned)' }}>
        <RomiIcon name="status-planned" size={16} />
        Awaiting review
      </span>
    );
  };

  return (
    <div className="flex flex-col h-full min-h-0">
      {/* Dense sub-toolbar */}
      <div
        className="flex flex-wrap items-center justify-between gap-2 px-4 py-2 border-b shrink-0"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="flex items-center gap-2 min-w-0">
          <h1 className="text-[14px] font-semibold truncate" style={{ color: 'var(--romi-text-primary)' }}>
            M0 Wireframe Gate — {spec.title}
          </h1>
          <span className="text-[11px] font-mono-romi shrink-0" style={{ color: 'var(--romi-text-muted)' }}>
            {spec.sectionRef} · {spec.dimensions}
          </span>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={() => setShowAnnotations((v) => !v)}
            aria-pressed={showAnnotations}
            className="px-2.5 text-[12px] border rounded-[3px] whitespace-nowrap shrink-0 cursor-pointer"
            style={{
              height: 'var(--romi-control-h)',
              backgroundColor: showAnnotations ? 'var(--romi-bg-selected)' : 'var(--romi-bg-subtle)',
              borderColor: showAnnotations ? 'var(--romi-accent)' : 'var(--romi-border)',
              color: 'var(--romi-text-primary)',
            }}
          >
            Annotations: {showAnnotations ? 'On' : 'Off'}
          </button>

          <button
            type="button"
            onClick={() => setShowGrid((v) => !v)}
            aria-pressed={showGrid}
            className="px-2.5 text-[12px] border rounded-[3px] whitespace-nowrap shrink-0 cursor-pointer"
            style={{
              height: 'var(--romi-control-h)',
              backgroundColor: showGrid ? 'var(--romi-bg-selected)' : 'var(--romi-bg-subtle)',
              borderColor: showGrid ? 'var(--romi-accent)' : 'var(--romi-border)',
              color: 'var(--romi-text-primary)',
            }}
          >
            16 px Grid: {showGrid ? 'On' : 'Off'}
          </button>

          <div
            className="inline-flex items-center border rounded-[3px] overflow-hidden shrink-0"
            style={{ borderColor: 'var(--romi-border)', height: 'var(--romi-control-h)' }}
            role="group"
            aria-label="Wireframe zoom"
          >
            {([100, 125, 150] as const).map((z) => (
              <button
                key={z}
                type="button"
                onClick={() => setZoom(z)}
                aria-pressed={zoom === z}
                className="px-2 h-full text-[11px] font-mono-romi whitespace-nowrap cursor-pointer"
                style={{
                  backgroundColor: zoom === z ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {z}%
              </button>
            ))}
          </div>

          <button
            type="button"
            onClick={() => setShowAudit((v) => !v)}
            aria-expanded={showAudit}
            className="px-2.5 text-[12px] border rounded-[3px] whitespace-nowrap shrink-0 cursor-pointer"
            style={{
              height: 'var(--romi-control-h)',
              backgroundColor: showAudit ? 'var(--romi-bg-selected)' : 'var(--romi-bg-subtle)',
              borderColor: showAudit ? 'var(--romi-accent)' : 'var(--romi-border)',
              color: 'var(--romi-text-primary)',
            }}
          >
            Forbidden-List Audit
          </button>
        </div>
      </div>

      {/* Main split: wireframe list + SVG viewport + inspector */}
      <div className="flex flex-1 min-h-0 overflow-hidden">
        {/* Wireframe selector list */}
        <div
          className="w-[244px] shrink-0 border-r overflow-y-auto"
          style={{ backgroundColor: 'var(--romi-bg-canvas)', borderColor: 'var(--romi-border)' }}
        >
          <div className="px-3 py-2 text-[11px] font-semibold border-b" style={{ color: 'var(--romi-text-secondary)', borderColor: 'var(--romi-border)' }}>
            Section 10 Wireframes (8)
          </div>
          <div role="listbox" aria-label="Wireframe screens">
            {WIREFRAME_SPECS.map((wf, idx) => {
              const ap = approvals[wf.id]?.state ?? 'pending';
              const active = wf.id === spec.id;
              return (
                <button
                  key={wf.id}
                  type="button"
                  role="option"
                  aria-selected={active}
                  onClick={() => onSelectId(wf.id)}
                  className="w-full text-left px-3 py-2 border-b flex flex-col gap-1 cursor-pointer"
                  style={{
                    backgroundColor: active ? 'var(--romi-bg-selected)' : 'transparent',
                    borderColor: 'var(--romi-border)',
                    boxShadow: active ? 'inset 2px 0 0 var(--romi-accent)' : 'none',
                  }}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[12px] font-medium truncate" style={{ color: 'var(--romi-text-primary)' }}>
                      {idx + 1}. {wf.title}
                    </span>
                  </div>
                  <div className="flex items-center justify-between gap-2 whitespace-nowrap">
                    <span className="text-[10.5px] font-mono-romi shrink-0" style={{ color: 'var(--romi-text-muted)' }}>
                      {wf.dimensions}
                    </span>
                    <span className="shrink-0">{renderStateGlyph(ap)}</span>
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        {/* Center SVG canvas + callouts */}
        <div className="flex-1 min-w-0 overflow-y-auto p-4 flex flex-col gap-4" style={{ backgroundColor: 'var(--romi-bg-canvas)' }}>
          {showAudit && (
            <section
              aria-label="Section 10 Forbidden-List Audit"
              className="border rounded-[3px] p-3 shrink-0"
              style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
            >
              <div className="flex items-center justify-between pb-2 mb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
                <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
                  Section 10 Forbidden-List Compliance Audit
                </h2>
                <button
                  type="button"
                  onClick={() => setShowAudit(false)}
                  className="text-[11px] px-2 py-0.5 border rounded-[2px] cursor-pointer"
                  style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-secondary)' }}
                >
                  Hide
                </button>
              </div>
              <table className="w-full border-collapse text-[12px]">
                <tbody>
                  {FORBIDDEN_LIST_AUDIT.map((item) => (
                    <tr key={item.rule} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                      <td className="py-1.5 pr-3" style={{ color: 'var(--romi-text-primary)' }}>{item.rule}</td>
                      <td className="py-1.5 text-right whitespace-nowrap font-mono-romi text-[11px]" style={{ color: 'var(--romi-status-done)' }}>
                        <span className="inline-flex items-center gap-1">
                          <RomiIcon name="status-done" size={16} />
                          {item.status}
                        </span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>
          )}

          {/* SVG Frame */}
          <div
            className="border rounded-[3px] overflow-x-auto shrink-0"
            style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
          >
            <div style={{ width: `${zoom}%`, minWidth: '100%' }}>
              <WireframeSvg
                id={spec.id}
                theme={theme}
                showAnnotations={showAnnotations}
                showGrid={showGrid}
              />
            </div>
          </div>

          {/* Lower details grid: Callout legend + Approval gate */}
          <div className="grid grid-cols-1 xl:grid-cols-12 gap-4 items-start">
            {/* Numbered Callout Table */}
            <div
              className="xl:col-span-7 border rounded-[3px] p-3"
              style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
            >
              <h2 className="text-[13px] font-semibold pb-2 mb-2 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
                Wireframe Annotations ({callouts.length})
              </h2>
              <p className="text-[12px] mb-3" style={{ color: 'var(--romi-text-secondary)' }}>
                {spec.summary}
              </p>
              <ol className="space-y-1.5 m-0 p-0 list-none">
                {callouts.map((c) => (
                  <li key={c.n} className="flex items-start gap-2 text-[12px]">
                    <span
                      className="inline-flex items-center justify-center w-5 h-5 rounded-[2px] text-[11px] font-mono-romi font-semibold shrink-0 mt-0.5"
                      style={{ backgroundColor: 'var(--romi-accent)', color: 'var(--romi-accent-text)' }}
                    >
                      {c.n}
                    </span>
                    <span style={{ color: 'var(--romi-text-primary)' }}>{c.label}</span>
                  </li>
                ))}
              </ol>
            </div>

            {/* Owner Sign-off Gate */}
            <div
              className="xl:col-span-5 border rounded-[3px] p-3 flex flex-col gap-3"
              style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
            >
              <div className="flex items-center justify-between pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
                <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
                  Owner Approval Gate
                </h2>
                {renderStateGlyph(currentApproval.state)}
              </div>

              <p className="text-[12px]" style={{ color: 'var(--romi-text-secondary)' }}>
                Per Section 10, Qt 6 production screens remain paused until Syed Hamza Ali Shah approves each M0 wireframe.
              </p>

              <div className="flex flex-col gap-1">
                <label htmlFor="wf-review-note" className="text-[11px] font-medium" style={{ color: 'var(--romi-text-secondary)' }}>
                  Review note (optional)
                </label>
                <textarea
                  id="wf-review-note"
                  rows={2}
                  value={currentApproval.note}
                  onChange={(e) => onUpdateApproval(spec.id, currentApproval.state, e.target.value)}
                  placeholder="Record layout feedback or revision requirements..."
                  className="w-full px-2.5 py-1.5 text-[12px] border rounded-[3px] resize-y"
                  style={{
                    backgroundColor: 'var(--romi-bg-canvas)',
                    borderColor: 'var(--romi-border-strong)',
                    color: 'var(--romi-text-primary)',
                  }}
                />
              </div>

              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  onClick={() => onUpdateApproval(spec.id, 'approved', currentApproval.note)}
                  className="px-3 text-[12px] font-medium rounded-[3px] border whitespace-nowrap cursor-pointer"
                  style={{
                    height: 'var(--romi-control-h)',
                    backgroundColor: 'var(--romi-accent)',
                    borderColor: 'var(--romi-accent)',
                    color: 'var(--romi-accent-text)',
                  }}
                >
                  Approve wireframe
                </button>
                <button
                  type="button"
                  onClick={() => onUpdateApproval(spec.id, 'revision', currentApproval.note)}
                  className="px-3 text-[12px] rounded-[3px] border whitespace-nowrap cursor-pointer"
                  style={{
                    height: 'var(--romi-control-h)',
                    backgroundColor: 'var(--romi-bg-subtle)',
                    borderColor: 'var(--romi-border-strong)',
                    color: 'var(--romi-text-primary)',
                  }}
                >
                  Request revision
                </button>
                {currentApproval.state !== 'pending' && (
                  <button
                    type="button"
                    onClick={() => onUpdateApproval(spec.id, 'pending', '')}
                    className="px-2.5 text-[12px] rounded-[3px] border whitespace-nowrap cursor-pointer"
                    style={{
                      height: 'var(--romi-control-h)',
                      backgroundColor: 'transparent',
                      borderColor: 'var(--romi-border)',
                      color: 'var(--romi-text-secondary)',
                    }}
                  >
                    Reset
                  </button>
                )}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
