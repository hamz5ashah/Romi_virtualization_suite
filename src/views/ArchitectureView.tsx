import { useState } from 'react';
import {
  HARDEST_PROBLEMS,
  M0_ADRS,
  REPO_LAYOUT,
} from '../data/architecture';
import { THEME_PALETTES, type ThemeMode } from '../lib/tokens';

interface ArchitectureViewProps {
  theme: ThemeMode;
}

export function ArchitectureView({ theme }: ArchitectureViewProps) {
  const [selectedAdrId, setSelectedAdrId] = useState(M0_ADRS[0].id);
  const t = THEME_PALETTES[theme];
  const adr = M0_ADRS.find((a) => a.id === selectedAdrId) ?? M0_ADRS[0];

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5" style={{ backgroundColor: 'var(--romi-bg-canvas)' }}>
      {/* Header */}
      <div className="pb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <h1 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
          Architecture, M0 ADRs &amp; Repository Layout
        </h1>
        <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
          Section 5, 6 &amp; 13: Multi-process isolation boundaries, KVM/WHP trait abstraction, 6 accepted M0 ADRs, and top three engineering risks.
        </p>
      </div>

      {/* Process Isolation SVG Diagram */}
      <section
        className="border rounded-[3px] p-4"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="flex items-center justify-between pb-2 mb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
          <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
            Process &amp; Privilege Isolation Architecture (ADR-0001 / ADR-0002)
          </h2>
          <span className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-text-muted)' }}>
            Closing or crashing romi GUI never stops running VMs
          </span>
        </div>

        <svg viewBox="0 0 920 260" className="w-full h-auto block" role="img" aria-label="Romi multi-process architecture diagram">
          <rect x="0" y="0" width="920" height="260" fill={t.bgCanvas} />

          {/* User session clients */}
          <rect x="20" y="20" width="190" height="58" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
          <text x="115" y="42" textAnchor="middle" fontSize="11.5" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">romi (Qt 6 Widgets)</text>
          <text x="115" y="59" textAnchor="middle" fontSize="10" fill={t.textSecondary} fontFamily="IBM Plex Mono, monospace">C++17 · Unprivileged UI</text>

          <rect x="20" y="98" width="190" height="58" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
          <text x="115" y="120" textAnchor="middle" fontSize="11.5" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">romictl (CLI)</text>
          <text x="115" y="137" textAnchor="middle" fontSize="10" fill={t.textSecondary} fontFamily="IBM Plex Mono, monospace">Rust · Full GUI parity</text>

          <rect x="20" y="176" width="190" height="58" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
          <text x="115" y="198" textAnchor="middle" fontSize="11.5" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">romi-api (REST/SSE)</text>
          <text x="115" y="215" textAnchor="middle" fontSize="10" fill={t.textSecondary} fontFamily="IBM Plex Mono, monospace">127.0.0.1 · Token auth</text>

          {/* IPC lines to romid */}
          <line x1="210" y1="49" x2="290" y2="120" stroke={t.borderStrong} strokeWidth="1.5" />
          <line x1="210" y1="127" x2="290" y2="127" stroke={t.borderStrong} strokeWidth="1.5" />
          <line x1="210" y1="205" x2="290" y2="136" stroke={t.borderStrong} strokeWidth="1.5" />
          <text x="250" y="114" textAnchor="middle" fontSize="9.5" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">Unix sock /</text>
          <text x="250" y="126" textAnchor="middle" fontSize="9.5" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">Named pipe</text>

          {/* romid */}
          <rect x="290" y="76" width="195" height="106" rx="3" fill={t.bgSelected} stroke={t.accent} strokeWidth="1.5" />
          <text x="387" y="102" textAnchor="middle" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">romid (Per-User Daemon)</text>
          <text x="387" y="122" textAnchor="middle" fontSize="10" fill={t.textSecondary} fontFamily="IBM Plex Mono, monospace">Rust · No root / admin</text>
          <text x="387" y="142" textAnchor="middle" fontSize="9.5" fill={t.textSecondary} fontFamily="IBM Plex Sans, sans-serif">VM Library · Virtual Switches</text>
          <text x="387" y="158" textAnchor="middle" fontSize="9.5" fill={t.textSecondary} fontFamily="IBM Plex Sans, sans-serif">Scheduling · FD Broker</text>

          {/* romi-helper */}
          <line x1="387" y1="182" x2="387" y2="202" stroke={t.borderStrong} strokeWidth="1.5" strokeDasharray="3 2" />
          <rect x="290" y="202" width="195" height="44" rx="3" fill={t.bgSurface} stroke={t.statusProgress} />
          <text x="387" y="221" textAnchor="middle" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">romi-helper (Narrow Privileged)</text>
          <text x="387" y="236" textAnchor="middle" fontSize="9.5" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">TAP/NDIS bridge · USB bind only</text>

          {/* Sandboxed VMMs */}
          <line x1="485" y1="106" x2="538" y2="66" stroke={t.borderStrong} strokeWidth="1.5" />
          <line x1="485" y1="146" x2="538" y2="170" stroke={t.borderStrong} strokeWidth="1.5" />

          <rect x="538" y="20" width="204" height="92" rx="3" fill={t.bgSurface} stroke={t.accent} />
          <text x="640" y="42" textAnchor="middle" fontSize="11.5" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">romi-vmm (VM #1)</text>
          <text x="640" y="59" textAnchor="middle" fontSize="9.5" fill={t.statusDone} fontFamily="IBM Plex Mono, monospace">Sandboxed Per-VM Process</text>
          <text x="640" y="77" textAnchor="middle" fontSize="9.5" fill={t.textSecondary} fontFamily="IBM Plex Sans, sans-serif">Devices · .rvd · vTPM · Net</text>
          <text x="640" y="95" textAnchor="middle" fontSize="9" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">seccomp+Landlock / AppContainer</text>

          <rect x="538" y="130" width="204" height="92" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
          <text x="640" y="152" textAnchor="middle" fontSize="11.5" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">romi-vmm (VM #N)</text>
          <text x="640" y="169" textAnchor="middle" fontSize="9.5" fill={t.statusDone} fontFamily="IBM Plex Mono, monospace">Isolated Sandbox Instance</text>
          <text x="640" y="187" textAnchor="middle" fontSize="9.5" fill={t.textSecondary} fontFamily="IBM Plex Sans, sans-serif">No cross-VM memory access</text>
          <text x="640" y="205" textAnchor="middle" fontSize="9" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">Zero host path open()</text>

          {/* Hypervisor trait -> KVM / WHP */}
          <line x1="742" y1="66" x2="778" y2="66" stroke={t.borderStrong} strokeWidth="1.5" />
          <line x1="742" y1="176" x2="778" y2="176" stroke={t.borderStrong} strokeWidth="1.5" />

          <rect x="778" y="20" width="124" height="202" rx="3" fill={t.bgSubtle} stroke={t.borderStrong} />
          <text x="840" y="44" textAnchor="middle" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Mono, monospace">Hypervisor</text>
          <text x="840" y="59" textAnchor="middle" fontSize="9.5" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">crates/romi-hv</text>
          <rect x="790" y="76" width="100" height="54" rx="2" fill={t.bgSurface} stroke={t.border} />
          <text x="840" y="99" textAnchor="middle" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">Linux KVM</text>
          <text x="840" y="116" textAnchor="middle" fontSize="9.5" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">/dev/kvm</text>
          <rect x="790" y="144" width="100" height="62" rx="2" fill={t.bgSurface} stroke={t.border} />
          <text x="840" y="167" textAnchor="middle" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily="IBM Plex Sans, sans-serif">Windows WHP</text>
          <text x="840" y="182" textAnchor="middle" fontSize="9" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">Hyper-V / VBS</text>
          <text x="840" y="195" textAnchor="middle" fontSize="9" fill={t.textMuted} fontFamily="IBM Plex Mono, monospace">WSL2 coexists</text>
        </svg>
      </section>

      {/* M0 ADRs Master-Detail */}
      <section className="grid grid-cols-1 lg:grid-cols-12 gap-4">
        <div
          className="lg:col-span-4 border rounded-[3px] overflow-hidden"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div className="px-3 py-2 text-[12px] font-semibold border-b" style={{ backgroundColor: 'var(--romi-bg-subtle)', borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}>
            M0 Architecture Decision Records (6)
          </div>
          <div>
            {M0_ADRS.map((item) => {
              const active = item.id === adr.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setSelectedAdrId(item.id)}
                  className="w-full text-left px-3 py-2.5 border-b last:border-b-0 cursor-pointer"
                  style={{
                    backgroundColor: active ? 'var(--romi-bg-selected)' : 'transparent',
                    borderColor: 'var(--romi-border)',
                    boxShadow: active ? 'inset 2px 0 0 var(--romi-accent)' : 'none',
                  }}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[11px] font-mono-romi font-semibold" style={{ color: 'var(--romi-accent-subtle-text)' }}>
                      {item.id}
                    </span>
                    <span className="text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
                      {item.area}
                    </span>
                  </div>
                  <div className="text-[12px] font-medium mt-0.5" style={{ color: 'var(--romi-text-primary)' }}>
                    {item.title}
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        <div
          className="lg:col-span-8 border rounded-[3px] p-4 space-y-3"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div className="flex flex-wrap items-center justify-between gap-2 pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
            <h3 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
              {adr.id}: {adr.title}
            </h3>
            <span className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-status-done)' }}>
              {adr.status} · {adr.area}
            </span>
          </div>

          <div>
            <div className="text-[11px] font-semibold mb-1" style={{ color: 'var(--romi-text-secondary)' }}>Context</div>
            <p className="text-[12.5px] m-0" style={{ color: 'var(--romi-text-primary)' }}>{adr.context}</p>
          </div>

          <div>
            <div className="text-[11px] font-semibold mb-1" style={{ color: 'var(--romi-text-secondary)' }}>Decision</div>
            <p className="text-[12.5px] m-0" style={{ color: 'var(--romi-text-primary)' }}>{adr.decision}</p>
          </div>

          <div>
            <div className="text-[11px] font-semibold mb-1" style={{ color: 'var(--romi-text-secondary)' }}>Alternatives Evaluated</div>
            <ul className="m-0 pl-4 space-y-1 text-[12px]" style={{ color: 'var(--romi-text-secondary)' }}>
              {adr.alternatives.map((alt) => (
                <li key={alt}>{alt}</li>
              ))}
            </ul>
          </div>

          <div className="p-2.5 border rounded-[2px]" style={{ backgroundColor: 'var(--romi-bg-canvas)', borderColor: 'var(--romi-border)' }}>
            <div className="text-[11px] font-semibold mb-0.5" style={{ color: 'var(--romi-text-primary)' }}>Security Impact</div>
            <div className="text-[12px]" style={{ color: 'var(--romi-text-secondary)' }}>{adr.securityImpact}</div>
          </div>

          <div>
            <div className="text-[11px] font-semibold mb-1" style={{ color: 'var(--romi-text-secondary)' }}>Consequences</div>
            <ul className="m-0 pl-4 space-y-1 text-[12px]" style={{ color: 'var(--romi-text-secondary)' }}>
              {adr.consequences.map((c) => (
                <li key={c}>{c}</li>
              ))}
            </ul>
          </div>
        </div>
      </section>

      {/* Three Hardest Problems & Proposed Repo Layout */}
      <div className="grid grid-cols-1 xl:grid-cols-12 gap-4">
        <section
          className="xl:col-span-7 border rounded-[3px] p-4 space-y-3"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <h2 className="text-[13px] font-semibold pb-2 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
            Three Hardest Engineering Problems &amp; De-Risking Plan (Section 13.2)
          </h2>
          <div className="space-y-3">
            {HARDEST_PROBLEMS.map((p) => (
              <div
                key={p.rank}
                className="p-3 border rounded-[3px] space-y-1.5"
                style={{ backgroundColor: 'var(--romi-bg-canvas)', borderColor: 'var(--romi-border)' }}
              >
                <div className="text-[12.5px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
                  {p.rank}. {p.title}
                </div>
                <p className="text-[12px] m-0" style={{ color: 'var(--romi-text-secondary)' }}>
                  <strong style={{ color: 'var(--romi-text-primary)' }}>Why hard:</strong> {p.whyHard}
                </p>
                <p className="text-[12px] m-0" style={{ color: 'var(--romi-text-secondary)' }}>
                  <strong style={{ color: 'var(--romi-text-primary)' }}>De-risk plan:</strong> {p.deriskPlan}
                </p>
                <div className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-accent-subtle-text)' }}>
                  Exit gate: {p.exitGate}
                </div>
              </div>
            ))}
          </div>
        </section>

        <section
          className="xl:col-span-5 border rounded-[3px] p-4 flex flex-col"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <h2 className="text-[13px] font-semibold pb-2 mb-3 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
            Proposed Repository Layout (Section 5 &amp; 13.3)
          </h2>
          <pre
            className="flex-1 m-0 p-3 text-[11px] font-mono-romi overflow-x-auto border rounded-[2px] leading-relaxed"
            style={{ backgroundColor: 'var(--romi-bg-canvas)', borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
          >
            {REPO_LAYOUT}
          </pre>
        </section>
      </div>
    </div>
  );
}
