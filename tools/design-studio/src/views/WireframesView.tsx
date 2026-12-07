import { useRef, useState } from 'react';
import { WireframeSvg, getWireframeCallouts } from '../components/WireframeSvg';
import { RomiIcon } from '../components/RomiIcons';
import {
  WIREFRAME_SPECS,
  countApprovedWireframes,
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
  const [zoom, setZoom] = useState<number>(100);
  const [copyStatus, setCopyStatus] = useState<string>('');
  const svgContainerRef = useRef<HTMLDivElement>(null);

  const spec = WIREFRAME_SPECS.find((w) => w.id === selectedId) ?? WIREFRAME_SPECS[0];
  const currentApproval: WireframeApproval = approvals[spec.id] ?? { state: 'pending', note: '' };
  const callouts = getWireframeCallouts(spec.id);
  const summary = countApprovedWireframes(approvals);

  const handleExportSvg = () => {
    const svgEl = svgContainerRef.current?.querySelector('svg');
    if (!svgEl) return;
    const serialized = new XMLSerializer().serializeToString(svgEl);
    const blob = new Blob([serialized], { type: 'image/svg+xml;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = spec.filename.split('/').pop() ?? `romi-wireframe-${spec.id}.svg`;
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
  };

  const handleCopySignoff = async () => {
    const lines = [
      'Romi M0-06 Wireframe Sign-off Summary',
      `Approved: ${summary.approved}/${summary.total} · Revisions: ${summary.revision} · Pending: ${summary.pending}`,
      '',
      ...WIREFRAME_SPECS.map((w, idx) => {
        const a = approvals[w.id] ?? { state: 'pending', note: '' };
        const label = a.state === 'approved' ? 'APPROVED' : a.state === 'revision' ? 'REVISION' : 'PENDING';
        return `${idx + 1}. ${w.title} (${w.filename}): ${label}${a.note.trim() ? ` — ${a.note.trim()}` : ''}`;
      }),
    ];
    try {
      await navigator.clipboard.writeText(lines.join('\n'));
      setCopyStatus('Sign-off summary copied.');
      setTimeout(() => setCopyStatus(''), 2500);
    } catch {
      setCopyStatus('Clipboard unavailable in this frame.');
      setTimeout(() => setCopyStatus(''), 2500);
    }
  };

  const stateBadge = (state: ApprovalState) => {
    if (state === 'approved') {
      return (
        <span className="inline-flex items-center gap-1 text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-status-done)' }}>
          <RomiIcon name="status-done" size={16} />
          <span>Approved</span>
        </span>
      );
    }
    if (state === 'revision') {
      return (
        <span className="inline-flex items-center gap-1 text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-status-blocked)' }}>
          <RomiIcon name="status-blocked" size={16} />
          <span>Revision</span>
        </span>
      );
    }
    return (
      <span className="inline-flex items-center gap-1 text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-status-progress)' }}>
        <RomiIcon name="status-progress" size={16} />
        <span>Pending</span>
      </span>
    );
  };

  return (
    <div className="flex h-full min-h-0">
      {/* Left rail: 8 wireframes */}
      <aside
        className="w-[244px] shrink-0 border-r flex flex-col min-h-0"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        aria-label="Wireframe screens"
      >
        <div
          className="px-3 py-2 border-b flex items-center justify-between gap-2"
          style={{ borderColor: 'var(--romi-border)' }}
        >
          <span className="text-[12px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            8 Wireframes (M0-06)
          </span>
          <span className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-text-muted)' }}>
            {summary.approved}/{summary.total}
          </span>
        </div>

        <div className="flex-1 overflow-y-auto">
          {WIREFRAME_SPECS.map((wf, index) => {
            const active = wf.id === spec.id;
            const approval = approvals[wf.id]?.state ?? 'pending';
            return (
              <button
                key={wf.id}
                type="button"
                onClick={() => onSelectId(wf.id)}
                className="w-full text-left px-3 py-2 border-b cursor-pointer block transition-colors"
                style={{
                  backgroundColor: active ? 'var(--romi-bg-selected)' : 'transparent',
                  borderColor: 'var(--romi-border)',
                  borderLeft: active ? '3px solid var(--romi-accent)' : '3px solid transparent',
                }}
              >
                <div className="flex items-center justify-between gap-2">
                  <span
                    className="text-[12.5px] font-medium truncate"
                    style={{ color: 'var(--romi-text-primary)' }}
                  >
                    {index + 1}. {wf.title}
                  </span>
                </div>
                <div className="mt-1 flex items-center justify-between gap-2">
                  <span className="text-[11px] font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-muted)' }}>
                    {wf.dimensions}
                  </span>
                  {stateBadge(approval)}
                </div>
              </button>
            );
          })}
        </div>

        <div
          className="p-2.5 border-t space-y-1.5"
          style={{ borderColor: 'var(--romi-border)', backgroundColor: 'var(--romi-bg-subtle)' }}
        >
          <div className="text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>
            Gate: Qt 6 code stays held until owner approves all 8 wireframes.
          </div>
          <button
            type="button"
            onClick={handleCopySignoff}
            className="w-full px-2.5 py-1 text-[12px] border rounded-[3px] cursor-pointer text-left flex items-center justify-between"
            style={{
              backgroundColor: 'var(--romi-bg-surface)',
              borderColor: 'var(--romi-control-border)',
              color: 'var(--romi-text-primary)',
            }}
          >
            <span>Copy sign-off summary</span>
            <span className="font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
              {summary.approved}/{summary.total}
            </span>
          </button>
          {copyStatus && (
            <div className="text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>
              {copyStatus}
            </div>
          )}
        </div>
      </aside>

      {/* Main wireframe canvas & inspector */}
      <div className="flex-1 min-w-0 flex flex-col min-h-0">
        {/* Toolbar */}
        <div
          className="px-3 py-1.5 border-b flex flex-wrap items-center justify-between gap-2"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div className="flex items-center gap-2 min-w-0">
            <h2 className="text-[14px] font-semibold truncate" style={{ color: 'var(--romi-text-primary)' }}>
              {spec.title}
            </h2>
            <span className="text-[11px] font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-muted)' }}>
              {spec.filename}
            </span>
          </div>

          <div className="flex items-center gap-1.5 flex-wrap">
            <label
              className="inline-flex items-center gap-1.5 px-2 py-1 text-[12px] border rounded-[3px] cursor-pointer select-none"
              style={{ borderColor: 'var(--romi-control-border)', color: 'var(--romi-text-primary)' }}
            >
              <input
                type="checkbox"
                checked={showAnnotations}
                onChange={(e) => setShowAnnotations(e.target.checked)}
              />
              <span>Annotations</span>
            </label>

            <label
              className="inline-flex items-center gap-1.5 px-2 py-1 text-[12px] border rounded-[3px] cursor-pointer select-none"
              style={{ borderColor: 'var(--romi-control-border)', color: 'var(--romi-text-primary)' }}
            >
              <input
                type="checkbox"
                checked={showGrid}
                onChange={(e) => setShowGrid(e.target.checked)}
              />
              <span>8 px grid</span>
            </label>

            <div
              className="inline-flex items-center border rounded-[3px] overflow-hidden"
              style={{ borderColor: 'var(--romi-control-border)' }}
              role="group"
              aria-label="Zoom level"
            >
              {[85, 100, 125].map((z) => (
                <button
                  key={z}
                  type="button"
                  onClick={() => setZoom(z)}
                  className="px-2 py-1 text-[11px] font-mono-romi cursor-pointer border-r last:border-r-0"
                  style={{
                    borderColor: 'var(--romi-border)',
                    backgroundColor: zoom === z ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                    color: zoom === z ? 'var(--romi-text-primary)' : 'var(--romi-text-secondary)',
                  }}
                >
                  {z}%
                </button>
              ))}
            </div>

            <button
              type="button"
              onClick={handleExportSvg}
              className="inline-flex items-center gap-1.5 px-2.5 py-1 text-[12px] border rounded-[3px] cursor-pointer"
              style={{
                backgroundColor: 'var(--romi-bg-surface)',
                borderColor: 'var(--romi-control-border)',
                color: 'var(--romi-text-primary)',
              }}
            >
              <RomiIcon name="download" size={16} />
              <span>Export SVG</span>
            </button>
          </div>
        </div>

        {/* Scrollable blueprint area */}
        <div
          className="flex-1 overflow-auto p-4 flex flex-col gap-4"
          style={{ backgroundColor: 'var(--romi-bg-canvas)' }}
        >
          <div className="text-[12.5px] leading-snug" style={{ color: 'var(--romi-text-secondary)' }}>
            {spec.summary}
          </div>

          {/* SVG Frame — shrink-0 prevents vertical clipping inside flex column */}
          <div
            ref={svgContainerRef}
            className="shrink-0 border rounded-[3px] p-2 overflow-auto"
            style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
          >
            <div style={{ width: `${zoom}%`, minWidth: zoom > 100 ? `${zoom}%` : '100%' }}>
              <WireframeSvg
                id={spec.id}
                theme={theme}
                showAnnotations={showAnnotations}
                showGrid={showGrid}
              />
            </div>
          </div>

          {/* Annotations + Approval Review Table */}
          <div className="grid grid-cols-1 xl:grid-cols-12 gap-4 shrink-0">
            <section
              className="xl:col-span-7 border rounded-[3px]"
              style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
            >
              <div
                className="px-3 py-2 border-b text-[12.5px] font-semibold"
                style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
              >
                Numbered Callouts & Specification Elements
              </div>
              <table className="w-full border-collapse text-[12px]">
                <thead>
                  <tr style={{ backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}>
                    <th className="text-left font-medium px-3 py-1.5 border-b w-10" style={{ borderColor: 'var(--romi-border)' }}>#</th>
                    <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Annotation</th>
                  </tr>
                </thead>
                <tbody>
                  {callouts.map((c) => (
                    <tr key={c.n} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                      <td className="px-3 py-1.5 font-mono-romi font-semibold" style={{ color: 'var(--romi-accent-subtle-text)' }}>
                        {c.n}
                      </td>
                      <td className="px-3 py-1.5" style={{ color: 'var(--romi-text-primary)' }}>
                        {c.label}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>

            <section
              className="xl:col-span-5 border rounded-[3px] flex flex-col"
              style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
            >
              <div
                className="px-3 py-2 border-b flex items-center justify-between"
                style={{ borderColor: 'var(--romi-border)' }}
              >
                <span className="text-[12.5px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
                  Owner Review Decision
                </span>
                {stateBadge(currentApproval.state)}
              </div>

              <div className="p-3 space-y-3 text-[12px]">
                <div className="flex items-center gap-1.5 flex-wrap" role="group" aria-label="Wireframe decision">
                  {(
                    [
                      { state: 'approved', label: 'Approve screen' },
                      { state: 'revision', label: 'Request revision' },
                      { state: 'pending', label: 'Reset to pending' },
                    ] as const
                  ).map((btn) => {
                    const isSelected = currentApproval.state === btn.state;
                    return (
                      <button
                        key={btn.state}
                        type="button"
                        onClick={() => onUpdateApproval(spec.id, btn.state, currentApproval.note)}
                        className="px-2.5 py-1 border rounded-[3px] cursor-pointer text-[12px]"
                        style={{
                          backgroundColor: isSelected ? 'var(--romi-accent)' : 'var(--romi-bg-surface)',
                          color: isSelected ? 'var(--romi-accent-text)' : 'var(--romi-text-primary)',
                          borderColor: isSelected ? 'var(--romi-accent)' : 'var(--romi-control-border)',
                        }}
                      >
                        {btn.label}
                      </button>
                    );
                  })}
                </div>

                <div>
                  <label
                    htmlFor={`note-${spec.id}`}
                    className="block text-[11.5px] mb-1"
                    style={{ color: 'var(--romi-text-secondary)' }}
                  >
                    Revision notes for {spec.title}
                  </label>
                  <textarea
                    id={`note-${spec.id}`}
                    rows={3}
                    value={currentApproval.note}
                    onChange={(e) => onUpdateApproval(spec.id, currentApproval.state, e.target.value)}
                    placeholder="Record exact layout, control, or shortcut changes..."
                    className="w-full px-2.5 py-1.5 border rounded-[3px] text-[12px] resize-y"
                    style={{
                      backgroundColor: 'var(--romi-bg-surface)',
                      borderColor: 'var(--romi-control-border)',
                      color: 'var(--romi-text-primary)',
                    }}
                  />
                </div>

                <div className="pt-1 border-t" style={{ borderColor: 'var(--romi-border)' }}>
                  <div className="text-[11px] font-medium mb-1" style={{ color: 'var(--romi-text-secondary)' }}>
                    Charter checklist ({spec.sectionRef})
                  </div>
                  <ul className="space-y-1 text-[11.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                    {spec.keyElements.map((item) => (
                      <li key={item} className="flex items-start gap-1.5">
                        <span className="font-mono-romi" style={{ color: 'var(--romi-text-muted)' }}>-</span>
                        <span>{item}</span>
                      </li>
                    ))}
                  </ul>
                </div>
              </div>
            </section>
          </div>
        </div>
      </div>
    </div>
  );
}
