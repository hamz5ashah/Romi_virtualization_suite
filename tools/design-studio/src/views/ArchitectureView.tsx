import { useState } from 'react';
import {
  ENVIRONMENT_OPTIONS,
  HARDEST_PROBLEMS,
  M0_ADRS,
  REPO_LAYOUT,
} from '../data/architecture';
import { FONT_STACKS, THEME_PALETTES, type ThemeMode } from '../lib/tokens';

interface ArchitectureViewProps {
  theme: ThemeMode;
}

export function ArchitectureView({ theme }: ArchitectureViewProps) {
  const [selectedAdrId, setSelectedAdrId] = useState(M0_ADRS[0].id);
  const selectedAdr = M0_ADRS.find((a) => a.id === selectedAdrId) ?? M0_ADRS[0];
  const t = THEME_PALETTES[theme];

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5">
      <div className="pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <h2 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
          Architecture, ADRs (0001–0008) & Repository Plan
        </h2>
        <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
          Multi-process isolation boundary, real ADR files in docs/adr/, top three technical risks, and honest native execution handoff.
        </p>
      </div>

      {/* Multi-process Architecture Diagram */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          1. Process & Sandbox Isolation Boundary (ADR-0001)
        </div>
        <div className="p-3 overflow-x-auto">
          <svg
            viewBox="0 0 920 260"
            className="w-full h-auto min-w-[740px]"
            role="img"
            aria-label="Romi multi-process isolation diagram"
          >
            <rect x="0" y="0" width="920" height="260" fill={t.bgCanvas} />

            {/* User Space Clients */}
            <rect x="20" y="20" width="190" height="58" rx="3" fill={t.bgSurface} stroke={t.controlBorder} />
            <text x="32" y="42" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={FONT_STACKS.mono}>romi (Qt 6 Widgets)</text>
            <text x="32" y="60" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>C++17 GUI · Zero guest RAM map</text>

            <rect x="20" y="96" width="190" height="58" rx="3" fill={t.bgSurface} stroke={t.controlBorder} />
            <text x="32" y="118" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={FONT_STACKS.mono}>romictl (Rust CLI)</text>
            <text x="32" y="136" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Full parity scriptable control</text>

            <rect x="20" y="172" width="190" height="64" rx="3" fill={t.bgSurface} stroke={t.controlBorder} />
            <text x="32" y="194" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={FONT_STACKS.mono}>romi-api (M9 optional)</text>
            <text x="32" y="212" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Loopback REST · Token + audit log</text>

            {/* Control plane arrows */}
            <line x1="210" y1="49" x2="286" y2="108" stroke={t.textSecondary} strokeWidth="1.2" />
            <line x1="210" y1="125" x2="286" y2="125" stroke={t.textSecondary} strokeWidth="1.2" />
            <line x1="210" y1="204" x2="286" y2="144" stroke={t.textSecondary} strokeWidth="1.2" />
            <text x="220" y="88" fontSize="9.5" fill={t.textMuted} fontFamily={FONT_STACKS.mono}>IPC</text>

            {/* romid */}
            <rect x="286" y="72" width="184" height="108" rx="3" fill={t.bgSelected} stroke={t.accent} strokeWidth="1.5" />
            <text x="300" y="96" fontSize="12.5" fontWeight="600" fill={t.textPrimary} fontFamily={FONT_STACKS.mono}>romid (per-user)</text>
            <text x="300" y="116" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Unprivileged daemon</text>
            <text x="300" y="134" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>VM lifecycle &amp; catalog</text>
            <text x="300" y="152" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Passes pre-opened FDs</text>
            <text x="300" y="168" fontSize="10" fill={t.accentSubtleText} fontFamily={FONT_STACKS.mono}>0600 UDS / DACL Pipe</text>

            {/* VMM sandbox boxes (widened to 204px so text has clean horizontal margin) */}
            <line x1="470" y1="106" x2="536" y2="66" stroke={t.textSecondary} strokeWidth="1.2" />
            <line x1="470" y1="142" x2="536" y2="174" stroke={t.textSecondary} strokeWidth="1.2" />

            <rect x="536" y="20" width="204" height="92" rx="3" fill={t.bgSurface} stroke={t.controlBorder} strokeDasharray="4 2" />
            <text x="548" y="42" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={FONT_STACKS.mono}>romi-vmm #1 (sandbox)</text>
            <text x="548" y="60" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>seccomp+Landlock / AppContainer</text>
            <text x="548" y="78" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Safe Rust devices + .rvd I/O</text>
            <text x="548" y="96" fontSize="10" fill={t.statusDone} fontFamily={FONT_STACKS.mono}>RO shm framebuffer -&gt; romi</text>

            <rect x="536" y="130" width="204" height="72" rx="3" fill={t.bgSurface} stroke={t.controlBorder} strokeDasharray="4 2" />
            <text x="548" y="152" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={FONT_STACKS.mono}>romi-vmm #N (sandbox)</text>
            <text x="548" y="170" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Isolated per-VM cgroup / Job</text>
            <text x="548" y="188" fontSize="10" fill={t.textMuted} fontFamily={FONT_STACKS.mono}>Hostile guest boundary</text>

            {/* romi-helper */}
            <rect x="286" y="198" width="184" height="46" rx="3" fill={t.bgSurface} stroke={t.statusProgress} />
            <text x="298" y="218" fontSize="11.5" fontWeight="600" fill={t.textPrimary} fontFamily={FONT_STACKS.mono}>romi-helper (narrow)</text>
            <text x="298" y="234" fontSize="10" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Bridged NIC / USB / Install only</text>
            <line x1="378" y1="180" x2="378" y2="198" stroke={t.statusProgress} strokeWidth="1.2" />

            {/* Host Hypervisor API */}
            <line x1="740" y1="66" x2="778" y2="108" stroke={t.textSecondary} strokeWidth="1.2" />
            <line x1="740" y1="166" x2="778" y2="132" stroke={t.textSecondary} strokeWidth="1.2" />
            <rect x="778" y="64" width="124" height="114" rx="3" fill={t.bgSubtle} stroke={t.controlBorder} />
            <text x="790" y="88" fontSize="11.5" fontWeight="600" fill={t.textPrimary} fontFamily={FONT_STACKS.mono}>Host OS HV</text>
            <text x="790" y="110" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Linux: /dev/kvm</text>
            <text x="790" y="128" fontSize="10.5" fill={t.textSecondary} fontFamily={FONT_STACKS.ui}>Win: WHP DLL</text>
            <text x="790" y="148" fontSize="10" fill={t.textMuted} fontFamily={FONT_STACKS.ui}>VBS/WSL2 safe</text>
            <text x="790" y="164" fontSize="10" fill={t.textMuted} fontFamily={FONT_STACKS.ui}>Zero ring-0 drv</text>
          </svg>
        </div>
      </section>

      {/* ADR Master-Detail */}
      <section
        className="border rounded-[3px] grid grid-cols-1 lg:grid-cols-12"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="lg:col-span-5 border-b lg:border-b-0 lg:border-r" style={{ borderColor: 'var(--romi-border)' }}>
          <div
            className="px-3 py-2 border-b text-[12.5px] font-semibold"
            style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
          >
            2. Architecture Decision Records (docs/adr/ADR-0001..0008.md)
          </div>
          {M0_ADRS.map((adr) => {
            const active = adr.id === selectedAdr.id;
            return (
              <button
                key={adr.id}
                type="button"
                onClick={() => setSelectedAdrId(adr.id)}
                className="w-full text-left px-3 py-2 border-b last:border-b-0 cursor-pointer block"
                style={{
                  borderColor: 'var(--romi-border)',
                  backgroundColor: active ? 'var(--romi-bg-selected)' : 'transparent',
                  borderLeft: active ? '3px solid var(--romi-accent)' : '3px solid transparent',
                }}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[11.5px] font-mono-romi font-semibold" style={{ color: 'var(--romi-accent-subtle-text)' }}>
                    {adr.id}
                  </span>
                  <span className="text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
                    {adr.area} · {adr.status}
                  </span>
                </div>
                <div className="text-[12.5px] mt-0.5" style={{ color: 'var(--romi-text-primary)' }}>
                  {adr.title}
                </div>
              </button>
            );
          })}
        </div>

        <div className="lg:col-span-7 p-4 space-y-3 text-[12.5px]">
          <div className="flex items-center justify-between gap-2 flex-wrap">
            <span className="font-mono-romi text-[12px] font-semibold" style={{ color: 'var(--romi-accent-subtle-text)' }}>
              {selectedAdr.id} · {selectedAdr.status}
            </span>
            <span className="text-[11.5px] font-mono-romi" style={{ color: 'var(--romi-text-muted)' }}>
              {selectedAdr.file}
            </span>
          </div>
          <h3 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            {selectedAdr.title}
          </h3>
          <div>
            <div className="text-[11.5px] font-semibold uppercase tracking-wide" style={{ color: 'var(--romi-text-muted)' }}>
              Context
            </div>
            <p className="mt-0.5 leading-relaxed" style={{ color: 'var(--romi-text-secondary)' }}>
              {selectedAdr.context}
            </p>
          </div>
          <div>
            <div className="text-[11.5px] font-semibold uppercase tracking-wide" style={{ color: 'var(--romi-text-muted)' }}>
              Decision
            </div>
            <p className="mt-0.5 leading-relaxed" style={{ color: 'var(--romi-text-primary)' }}>
              {selectedAdr.decision}
            </p>
          </div>
          <div>
            <div className="text-[11.5px] font-semibold uppercase tracking-wide" style={{ color: 'var(--romi-text-muted)' }}>
              Alternatives Rejected
            </div>
            <ul className="mt-0.5 space-y-1" style={{ color: 'var(--romi-text-secondary)' }}>
              {selectedAdr.alternatives.map((alt) => (
                <li key={alt}>- {alt}</li>
              ))}
            </ul>
          </div>
          <div>
            <div className="text-[11.5px] font-semibold uppercase tracking-wide" style={{ color: 'var(--romi-text-muted)' }}>
              Security Impact
            </div>
            <p className="mt-0.5 leading-relaxed" style={{ color: 'var(--romi-text-secondary)' }}>
              {selectedAdr.securityImpact}
            </p>
          </div>
          <div>
            <div className="text-[11.5px] font-semibold uppercase tracking-wide" style={{ color: 'var(--romi-text-muted)' }}>
              Consequences & Verification
            </div>
            <ul className="mt-0.5 space-y-1" style={{ color: 'var(--romi-text-secondary)' }}>
              {selectedAdr.consequences.map((c) => (
                <li key={c}>- {c}</li>
              ))}
            </ul>
          </div>
        </div>
      </section>

      {/* Top 3 Hardest Problems */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          3. Top Three Hardest Engineering Problems & De-Risk Plan (Kickoff Deliverable)
        </div>
        <table className="w-full border-collapse text-[12px]">
          <thead>
            <tr style={{ backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}>
              <th className="text-left font-medium px-3 py-1.5 border-b w-8" style={{ borderColor: 'var(--romi-border)' }}>#</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Problem</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>De-Risk Plan</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Exit Gate</th>
            </tr>
          </thead>
          <tbody>
            {HARDEST_PROBLEMS.map((hp) => (
              <tr key={hp.rank} className="border-b last:border-b-0 align-top" style={{ borderColor: 'var(--romi-border)' }}>
                <td className="px-3 py-2 font-mono-romi font-semibold" style={{ color: 'var(--romi-accent-subtle-text)' }}>
                  {hp.rank}
                </td>
                <td className="px-3 py-2">
                  <div className="font-medium" style={{ color: 'var(--romi-text-primary)' }}>{hp.title}</div>
                  <div className="mt-1 text-[11.5px]" style={{ color: 'var(--romi-text-secondary)' }}>{hp.whyHard}</div>
                </td>
                <td className="px-3 py-2" style={{ color: 'var(--romi-text-secondary)' }}>{hp.deriskPlan}</td>
                <td className="px-3 py-2 font-mono-romi text-[11.5px]" style={{ color: 'var(--romi-text-primary)' }}>
                  {hp.exitGate}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      {/* Repo Layout & Environment Options */}
      <div className="grid grid-cols-1 lg:grid-cols-12 gap-4">
        <section
          className="lg:col-span-5 border rounded-[3px]"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div
            className="px-3 py-2 border-b text-[12.5px] font-semibold"
            style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
          >
            4. Actual Repository Layout
          </div>
          <pre
            className="p-3 text-[11.5px] font-mono-romi overflow-x-auto leading-relaxed"
            style={{ color: 'var(--romi-text-primary)' }}
          >
            {REPO_LAYOUT}
          </pre>
        </section>

        <section
          className="lg:col-span-7 border rounded-[3px]"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div
            className="px-3 py-2 border-b text-[12.5px] font-semibold"
            style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
          >
            5. Environment Constraint & Approved Option A Path (Rule 3)
          </div>
          <div className="p-3 space-y-2.5 text-[12px]">
            <div
              className="p-2.5 border rounded-[2px]"
              style={{ backgroundColor: 'var(--romi-bg-subtle)', borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
            >
              <span className="font-semibold">Container probe:</span> Linux 4.19.0-gvisor x86_64 · No rustc/cargo, no /dev/kvm, no Windows WHP, no Qt 6. Option A approved by owner.
            </div>
            {ENVIRONMENT_OPTIONS.map((opt) => (
              <div
                key={opt.id}
                className="p-2.5 border rounded-[2px]"
                style={{
                  borderColor: opt.recommended ? 'var(--romi-accent)' : 'var(--romi-border)',
                  backgroundColor: opt.recommended ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                }}
              >
                <div className="font-medium flex items-center justify-between gap-2" style={{ color: 'var(--romi-text-primary)' }}>
                  <span>{opt.label}</span>
                  {opt.recommended && (
                    <span className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-accent-subtle-text)' }}>
                      APPROVED
                    </span>
                  )}
                </div>
                <div className="mt-1 grid grid-cols-1 md:grid-cols-2 gap-2 text-[11.5px]">
                  <div style={{ color: 'var(--romi-text-secondary)' }}>
                    <span className="font-medium" style={{ color: 'var(--romi-text-primary)' }}>Pros:</span>{' '}
                    {opt.pros.join(' ')}
                  </div>
                  <div style={{ color: 'var(--romi-text-secondary)' }}>
                    <span className="font-medium" style={{ color: 'var(--romi-text-primary)' }}>Trade-off:</span>{' '}
                    {opt.cons.join(' ')}
                  </div>
                </div>
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}
