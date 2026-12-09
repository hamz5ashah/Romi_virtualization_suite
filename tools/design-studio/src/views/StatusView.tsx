import { useState } from 'react';
import { RomiIcon, type RomiIconName } from '../components/RomiIcons';
import {
  STATUS_ITEMS,
  STUB_LEDGER,
  countByStatus,
  filterStatusItems,
  type FeatureStatus,
  type MilestoneId,
} from '../lib/status';

const MILESTONES: Array<MilestoneId | 'ALL'> = [
  'ALL', 'M0', 'M1', 'M2', 'M3', 'M4', 'M5', 'M6', 'M7', 'M8', 'M9', 'M10',
];

const STATUS_OPTIONS: Array<FeatureStatus | 'ALL'> = [
  'ALL',
  'Done (tested)',
  'Written',
  'In progress',
  'Blocked',
  'Planned',
];

function statusVisual(status: FeatureStatus): { icon: RomiIconName; color: string } {
  switch (status) {
    case 'Done (tested)':
      return { icon: 'status-done', color: 'var(--romi-status-done)' };
    case 'Written':
      return { icon: 'status-written', color: 'var(--romi-text-primary)' };
    case 'In progress':
      return { icon: 'status-progress', color: 'var(--romi-status-progress)' };
    case 'Blocked':
      return { icon: 'status-blocked', color: 'var(--romi-status-blocked)' };
    case 'Planned':
      return { icon: 'status-planned', color: 'var(--romi-status-planned)' };
  }
}

export function StatusView() {
  const [milestone, setMilestone] = useState<MilestoneId | 'ALL'>('ALL');
  const [status, setStatus] = useState<FeatureStatus | 'ALL'>('ALL');
  const [query, setQuery] = useState('');

  const filtered = filterStatusItems(STATUS_ITEMS, { milestone, status, query });
  const counts = countByStatus(STATUS_ITEMS);
  const m0Items = STATUS_ITEMS.filter((i) => i.milestone === 'M0');
  const m0Counts = countByStatus(m0Items);

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5">
      <div className="pb-2 border-b flex flex-wrap items-center justify-between gap-2" style={{ borderColor: 'var(--romi-border)' }}>
        <div>
          <h2 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            Honest Progress Ledger (STATUS.md & FEATURES.md)
          </h2>
          <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
            Docs are Written (never tested). M0-06 stays In progress until wireframe sign-off; M0-08 passed CI run #5 (25b3d49); M0-09/10 remain Blocked.
          </p>
        </div>

        <div className="text-[11.5px] font-mono-romi" style={{ color: 'var(--romi-text-secondary)' }}>
          M0: {m0Counts['Done (tested)']} Done (tested) · {m0Counts.Written} Written · {m0Counts['In progress']} In progress · {m0Counts.Blocked} Blocked
        </div>
      </div>

      {/* Filter Bar */}
      <div className="flex flex-wrap items-center gap-2">
        <div
          className="inline-flex items-center gap-1.5 px-2 py-1 border rounded-[3px] min-w-[220px]"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-control-border)' }}
        >
          <RomiIcon name="search" size={16} />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filter by ID, area, or notes..."
            aria-label="Filter status items"
            className="bg-transparent border-0 outline-none text-[12px] flex-1"
            style={{ color: 'var(--romi-text-primary)' }}
          />
        </div>

        <label className="inline-flex items-center gap-1.5 text-[12px]" style={{ color: 'var(--romi-text-secondary)' }}>
          <span>Milestone:</span>
          <select
            value={milestone}
            onChange={(e) => setMilestone(e.target.value as MilestoneId | 'ALL')}
            className="px-2 py-1 border rounded-[3px] text-[12px]"
            style={{
              backgroundColor: 'var(--romi-bg-surface)',
              borderColor: 'var(--romi-control-border)',
              color: 'var(--romi-text-primary)',
            }}
          >
            {MILESTONES.map((m) => (
              <option key={m} value={m}>
                {m === 'ALL' ? 'All milestones (M0–M10)' : m}
              </option>
            ))}
          </select>
        </label>

        <div
          className="inline-flex border rounded-[3px] overflow-hidden flex-wrap"
          style={{ borderColor: 'var(--romi-control-border)' }}
          role="group"
          aria-label="Filter by status"
        >
          {STATUS_OPTIONS.map((opt) => {
            const active = status === opt;
            const count = opt === 'ALL' ? STATUS_ITEMS.length : counts[opt];
            return (
              <button
                key={opt}
                type="button"
                onClick={() => setStatus(opt)}
                className="px-2 py-1 text-[11.5px] cursor-pointer border-r last:border-r-0"
                style={{
                  borderColor: 'var(--romi-border)',
                  backgroundColor: active ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                {opt === 'ALL' ? 'All' : opt} ({count})
              </button>
            );
          })}
        </div>
      </div>

      {/* Main Feature Matrix Table */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[12px]">
            <thead>
              <tr style={{ backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}>
                <th className="text-left font-medium px-3 py-1.5 border-b whitespace-nowrap" style={{ borderColor: 'var(--romi-border)' }}>ID</th>
                <th className="text-left font-medium px-3 py-1.5 border-b whitespace-nowrap" style={{ borderColor: 'var(--romi-border)' }}>Area</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Deliverable</th>
                <th className="text-left font-medium px-3 py-1.5 border-b whitespace-nowrap" style={{ borderColor: 'var(--romi-border)' }}>Status</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Acceptance Gate &amp; Honest Notes</th>
              </tr>
            </thead>
            <tbody>
              {filtered.length === 0 ? (
                <tr>
                  <td colSpan={5} className="px-3 py-6 text-center" style={{ color: 'var(--romi-text-muted)' }}>
                    No deliverables match the active filter.
                  </td>
                </tr>
              ) : (
                filtered.map((item) => {
                  const vis = statusVisual(item.status);
                  return (
                    <tr key={item.id} className="border-b last:border-b-0 align-top" style={{ borderColor: 'var(--romi-border)' }}>
                      <td className="px-3 py-2 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-primary)' }}>
                        {item.id}
                      </td>
                      <td className="px-3 py-2 whitespace-nowrap" style={{ color: 'var(--romi-text-secondary)' }}>
                        {item.area}
                      </td>
                      <td className="px-3 py-2 font-medium" style={{ color: 'var(--romi-text-primary)' }}>
                        {item.title}
                      </td>
                      <td className="px-3 py-2 whitespace-nowrap">
                        <span className="inline-flex items-center gap-1 font-medium" style={{ color: vis.color }}>
                          <RomiIcon name={vis.icon} size={16} />
                          <span>{item.status}</span>
                        </span>
                      </td>
                      <td className="px-3 py-2" style={{ color: 'var(--romi-text-secondary)' }}>
                        <div>{item.acceptanceTest}</div>
                        <div className="mt-0.5 text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
                          {item.notes}
                        </div>
                      </td>
                    </tr>
                  );
                })
              )}
            </tbody>
          </table>
        </div>
      </section>

      {/* Open STUB(romi) Ledger */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          Open STUB(romi) Ledger (Rule 2 — All Stubs Explicitly Tracked)
        </div>
        <table className="w-full border-collapse text-[12px]">
          <thead>
            <tr style={{ backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Marker</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Target Location</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Milestone</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Blocker</th>
            </tr>
          </thead>
          <tbody>
            {STUB_LEDGER.map((stub) => (
              <tr key={stub.marker} className="border-b last:border-b-0" style={{ borderColor: 'var(--romi-border)' }}>
                <td className="px-3 py-2 font-mono-romi" style={{ color: 'var(--romi-status-blocked)' }}>{stub.marker}</td>
                <td className="px-3 py-2 font-mono-romi" style={{ color: 'var(--romi-text-primary)' }}>{stub.location}</td>
                <td className="px-3 py-2 font-mono-romi" style={{ color: 'var(--romi-text-secondary)' }}>{stub.milestone}</td>
                <td className="px-3 py-2" style={{ color: 'var(--romi-text-secondary)' }}>{stub.blocker}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
}
