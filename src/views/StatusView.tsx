import { useState } from 'react';
import { RomiIcon } from '../components/RomiIcons';
import { ENVIRONMENT_OPTIONS } from '../data/architecture';
import {
  STATUS_ITEMS,
  STUB_LEDGER,
  countByStatus,
  filterStatusItems,
  type FeatureStatus,
  type MilestoneId,
} from '../lib/status';

const MILESTONES: Array<MilestoneId | 'ALL'> = [
  'ALL',
  'M0',
  'M1',
  'M2',
  'M3',
  'M4',
  'M5',
  'M6',
  'M7',
  'M8',
  'M9',
  'M10',
];

const STATUSES: Array<FeatureStatus | 'ALL'> = [
  'ALL',
  'Done (tested)',
  'In progress',
  'Blocked',
  'Planned',
];

export function StatusView() {
  const [milestone, setMilestone] = useState<MilestoneId | 'ALL'>('M0');
  const [statusFilter, setStatusFilter] = useState<FeatureStatus | 'ALL'>('ALL');
  const [query, setQuery] = useState('');

  const filtered = filterStatusItems(STATUS_ITEMS, {
    milestone,
    status: statusFilter,
    query,
  });

  const m0Counts = countByStatus(STATUS_ITEMS.filter((i) => i.milestone === 'M0'));

  const renderStatus = (s: FeatureStatus) => {
    switch (s) {
      case 'Done (tested)':
        return (
          <span className="inline-flex items-center gap-1 font-mono-romi text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-status-done)' }}>
            <RomiIcon name="status-done" size={16} />
            Done (tested)
          </span>
        );
      case 'In progress':
        return (
          <span className="inline-flex items-center gap-1 font-mono-romi text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-status-progress)' }}>
            <RomiIcon name="status-progress" size={16} />
            In progress
          </span>
        );
      case 'Blocked':
        return (
          <span className="inline-flex items-center gap-1 font-mono-romi text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-status-blocked)' }}>
            <RomiIcon name="status-blocked" size={16} />
            Blocked
          </span>
        );
      case 'Planned':
        return (
          <span className="inline-flex items-center gap-1 font-mono-romi text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-status-planned)' }}>
            <RomiIcon name="status-planned" size={16} />
            Planned
          </span>
        );
    }
  };

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5" style={{ backgroundColor: 'var(--romi-bg-canvas)' }}>
      {/* Header */}
      <div className="pb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <h1 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
          Honest Status Ledger (STATUS.md &amp; FEATURES.md)
        </h1>
        <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
          Rule 2 &amp; Rule 3: Every deliverable is strictly Done (tested), In progress, Planned, or Blocked. Zero unverified benchmarks or fake native binaries.
        </p>
      </div>

      {/* Honest Environment Blocker Disclosure */}
      <section
        className="border rounded-[3px] p-4 space-y-3"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-status-blocked)' }}
      >
        <div className="flex items-center justify-between gap-2 pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
          <h2 className="text-[13px] font-semibold inline-flex items-center gap-1.5" style={{ color: 'var(--romi-status-blocked)' }}>
            <RomiIcon name="status-blocked" size={16} />
            Honest Scope Disclosure — Environment Blockers for Native M0 Binaries
          </h2>
          <span className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-text-muted)' }}>
            Host: Linux 4.19.0-gvisor x86_64
          </span>
        </div>

        <p className="text-[12px] m-0" style={{ color: 'var(--romi-text-primary)' }}>
          This container provides Node.js, Vite, TypeScript, and headless Chromium, but does <strong>not</strong> have <code className="font-mono-romi">rustc</code>/<code className="font-mono-romi">cargo</code>, <code className="font-mono-romi">/dev/kvm</code>, Windows Hypervisor Platform (WHP), or Qt 6 installed. Accordingly, M0-08, M0-09, and M0-10 are truthfully marked <strong>Blocked</strong> rather than mocked.
        </p>

        <div className="grid grid-cols-1 lg:grid-cols-3 gap-3">
          {ENVIRONMENT_OPTIONS.map((opt) => (
            <div
              key={opt.id}
              className="p-3 border rounded-[3px] space-y-1.5"
              style={{
                backgroundColor: opt.recommended ? 'var(--romi-bg-selected)' : 'var(--romi-bg-canvas)',
                borderColor: opt.recommended ? 'var(--romi-accent)' : 'var(--romi-border)',
              }}
            >
              <div className="text-[12px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
                {opt.label}
              </div>
              {opt.recommended && (
                <div className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-accent-subtle-text)' }}>
                  Recommended option
                </div>
              )}
              <ul className="m-0 pl-4 space-y-0.5 text-[11.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                {opt.pros.map((p) => (
                  <li key={p}>Pro: {p}</li>
                ))}
                {opt.cons.map((c) => (
                  <li key={c}>Trade-off: {c}</li>
                ))}
              </ul>
            </div>
          ))}
        </div>
      </section>

      {/* Milestone Filter Bar + Table */}
      <section
        className="border rounded-[3px] p-4 space-y-3"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="flex flex-wrap items-center justify-between gap-2 pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
          <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            M0 Task List &amp; M1–M10 Roadmap Acceptance Matrix
          </h2>
          <div className="text-[11px] font-mono-romi tabular-nums" style={{ color: 'var(--romi-text-secondary)' }}>
            M0 summary: {m0Counts['Done (tested)']} Done (tested) · {m0Counts.Blocked} Blocked · {m0Counts['In progress']} In progress
          </div>
        </div>

        {/* Filters */}
        <div className="flex flex-wrap items-center gap-2">
          <label htmlFor="status-milestone" className="text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>
            Milestone
          </label>
          <select
            id="status-milestone"
            value={milestone}
            onChange={(e) => setMilestone(e.target.value as MilestoneId | 'ALL')}
            className="px-2 text-[12px] border rounded-[3px]"
            style={{
              height: 'var(--romi-control-h)',
              backgroundColor: 'var(--romi-bg-canvas)',
              borderColor: 'var(--romi-border-strong)',
              color: 'var(--romi-text-primary)',
            }}
          >
            {MILESTONES.map((m) => (
              <option key={m} value={m}>
                {m === 'ALL' ? 'All milestones (M0–M10)' : m}
              </option>
            ))}
          </select>

          <div className="inline-flex border rounded-[3px] overflow-hidden" style={{ borderColor: 'var(--romi-border)' }}>
            {STATUSES.map((st) => (
              <button
                key={st}
                type="button"
                onClick={() => setStatusFilter(st)}
                aria-pressed={statusFilter === st}
                className="px-2.5 text-[11.5px] whitespace-nowrap cursor-pointer"
                style={{
                  height: 'var(--romi-control-h)',
                  backgroundColor: statusFilter === st ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {st === 'ALL' ? 'All statuses' : st}
              </button>
            ))}
          </div>

          <div className="flex-1 min-w-[180px] relative">
            <label htmlFor="status-search" className="sr-only">Filter tasks</label>
            <input
              id="status-search"
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Filter by ID, deliverable, or note..."
              className="w-full px-2.5 text-[12px] border rounded-[3px]"
              style={{
                height: 'var(--romi-control-h)',
                backgroundColor: 'var(--romi-bg-canvas)',
                borderColor: 'var(--romi-border-strong)',
                color: 'var(--romi-text-primary)',
              }}
            />
          </div>
        </div>

        {/* Table */}
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[12px]">
            <thead>
              <tr className="border-b text-left text-[11px]" style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-secondary)' }}>
                <th className="py-1.5 pr-3 font-semibold">ID</th>
                <th className="py-1.5 px-3 font-semibold">Area</th>
                <th className="py-1.5 px-3 font-semibold">Deliverable</th>
                <th className="py-1.5 px-3 font-semibold">Acceptance Test</th>
                <th className="py-1.5 pl-3 font-semibold text-right">Status</th>
              </tr>
            </thead>
            <tbody>
              {filtered.length === 0 ? (
                <tr>
                  <td colSpan={5} className="py-6 text-center text-[12px]" style={{ color: 'var(--romi-text-muted)' }}>
                    No deliverables match the active filter.
                  </td>
                </tr>
              ) : (
                filtered.map((item) => (
                  <tr key={item.id} className="border-b last:border-b-0 align-top" style={{ borderColor: 'var(--romi-border)' }}>
                    <td className="py-2 pr-3 font-mono-romi text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-text-primary)' }}>
                      {item.id}
                    </td>
                    <td className="py-2 px-3 whitespace-nowrap" style={{ color: 'var(--romi-text-secondary)' }}>
                      {item.area}
                    </td>
                    <td className="py-2 px-3">
                      <div className="font-medium" style={{ color: 'var(--romi-text-primary)' }}>{item.title}</div>
                      <div className="text-[11px] mt-0.5" style={{ color: 'var(--romi-text-muted)' }}>{item.notes}</div>
                    </td>
                    <td className="py-2 px-3 text-[11.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                      {item.acceptanceTest}
                    </td>
                    <td className="py-2 pl-3 text-right">
                      {renderStatus(item.status)}
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </section>

      {/* STUB(romi) Ledger */}
      <section
        className="border rounded-[3px] p-4"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <h2 className="text-[13px] font-semibold pb-2 mb-3 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
          STUB(romi) Ledger ({STUB_LEDGER.length})
        </h2>
        <table className="w-full border-collapse text-[12px]">
          <thead>
            <tr className="border-b text-left text-[11px]" style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-secondary)' }}>
              <th className="py-1.5 pr-3 font-semibold">Marker</th>
              <th className="py-1.5 px-3 font-semibold">Target Location</th>
              <th className="py-1.5 px-3 font-semibold">Milestone</th>
              <th className="py-1.5 pl-3 font-semibold">Blocking Cause</th>
            </tr>
          </thead>
          <tbody>
            {STUB_LEDGER.map((s) => (
              <tr key={s.marker} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                <td className="py-1.5 pr-3 font-mono-romi text-[11px]" style={{ color: 'var(--romi-accent-subtle-text)' }}>{s.marker}</td>
                <td className="py-1.5 px-3 font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-primary)' }}>{s.location}</td>
                <td className="py-1.5 px-3 font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>{s.milestone}</td>
                <td className="py-1.5 pl-3 text-[12px]" style={{ color: 'var(--romi-text-secondary)' }}>{s.blocker}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
}
