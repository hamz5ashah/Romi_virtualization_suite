import { SANDBOX_MATRIX, THREAT_SURFACES } from '../data/architecture';

export function ThreatModelView() {
  return (
    <div className="h-full overflow-y-auto p-4 space-y-5" style={{ backgroundColor: 'var(--romi-bg-canvas)' }}>
      {/* Header */}
      <div className="pb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <h1 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
          Threat Model v1 (Section 9 · Security Engineering)
        </h1>
        <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
          Adversary assumption: a fully compromised guest OS (ring 0 inside the VM) attempting VM escape, host denial of service, cross-VM data exfiltration, or local privilege escalation. Every byte from a guest is treated as hostile.
        </p>
      </div>

      {/* Hostile Guest Surface Table */}
      <section
        className="border rounded-[3px] p-4"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <h2 className="text-[13px] font-semibold pb-2 mb-3 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
          Hostile Guest Attack Surfaces &amp; Continuous Fuzz Targets
        </h2>
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[12px]">
            <thead>
              <tr className="border-b text-left text-[11px]" style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-secondary)' }}>
                <th className="py-1.5 pr-3 font-semibold">Attack Surface</th>
                <th className="py-1.5 px-3 font-semibold">Hostile Vector</th>
                <th className="py-1.5 px-3 font-semibold">Mitigation &amp; Invariants</th>
                <th className="py-1.5 px-3 font-semibold">Fuzz Targets</th>
                <th className="py-1.5 pl-3 font-semibold text-right">Due</th>
              </tr>
            </thead>
            <tbody>
              {THREAT_SURFACES.map((row) => (
                <tr key={row.surface} className="border-b last:border-b-0 align-top" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="py-2 pr-3 font-medium whitespace-nowrap" style={{ color: 'var(--romi-text-primary)' }}>
                    {row.surface}
                  </td>
                  <td className="py-2 px-3" style={{ color: 'var(--romi-text-secondary)' }}>
                    {row.vector}
                  </td>
                  <td className="py-2 px-3" style={{ color: 'var(--romi-text-primary)' }}>
                    {row.mitigation}
                  </td>
                  <td className="py-2 px-3 font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-secondary)' }}>
                    {row.fuzzTarget}
                  </td>
                  <td className="py-2 pl-3 text-right font-mono-romi text-[11px] whitespace-nowrap" style={{ color: 'var(--romi-text-muted)' }}>
                    {row.milestone}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      {/* Linux vs Windows Sandbox Matrix */}
      <section
        className="border rounded-[3px] p-4"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <h2 className="text-[13px] font-semibold pb-2 mb-3 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
          Per-VM Sandbox Containment Matrix (romi-vmm)
        </h2>
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[12px]">
            <thead>
              <tr className="border-b text-left text-[11px]" style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-secondary)' }}>
                <th className="py-1.5 pr-3 font-semibold">Control Layer</th>
                <th className="py-1.5 px-3 font-semibold">Linux Host (x86-64)</th>
                <th className="py-1.5 pl-3 font-semibold">Windows 10/11 Host (x64)</th>
              </tr>
            </thead>
            <tbody>
              {SANDBOX_MATRIX.map((row) => (
                <tr key={row.control} className="border-b last:border-b-0 align-top" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="py-2 pr-3 font-medium whitespace-nowrap" style={{ color: 'var(--romi-text-primary)' }}>
                    {row.control}
                  </td>
                  <td className="py-2 px-3" style={{ color: 'var(--romi-text-secondary)' }}>
                    {row.linux}
                  </td>
                  <td className="py-2 pl-3" style={{ color: 'var(--romi-text-secondary)' }}>
                    {row.windows}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      {/* Supply Chain & Secrets Rules */}
      <section
        className="border rounded-[3px] p-4 space-y-2"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <h2 className="text-[13px] font-semibold pb-2 border-b" style={{ color: 'var(--romi-text-primary)', borderColor: 'var(--romi-border)' }}>
          Memory Safety, Supply Chain &amp; Disclosure Gates
        </h2>
        <ul className="m-0 pl-4 space-y-1.5 text-[12px]" style={{ color: 'var(--romi-text-secondary)' }}>
          <li>
            <strong style={{ color: 'var(--romi-text-primary)' }}>Rust memory safety:</strong> Every crate outside small audited FFI modules (<code className="font-mono-romi">romi-hv</code>, OS sandbox setup) enforces <code className="font-mono-romi">#![forbid(unsafe_code)]</code>. Every <code className="font-mono-romi">unsafe</code> block carries a written safety invariant audited with Miri and sanitizers in CI.
          </li>
          <li>
            <strong style={{ color: 'var(--romi-text-primary)' }}>Supply chain:</strong> Dependencies pinned and vendored; <code className="font-mono-romi">cargo-deny</code>, <code className="font-mono-romi">cargo-audit</code>, and CycloneDX SBOM run in CI on every commit.
          </li>
          <li>
            <strong style={{ color: 'var(--romi-text-primary)' }}>Strict isolation lab profile:</strong> Single toggle disables clipboard, drag-and-drop, shared folders, and guest agent, isolates networking, and enables auto-revert on close.
          </li>
          <li>
            <strong style={{ color: 'var(--romi-text-primary)' }}>Coordinated disclosure:</strong> Published in repository root <code className="font-mono-romi">SECURITY.md</code> (72-hour acknowledgment, 90-day disclosure window).
          </li>
        </ul>
      </section>
    </div>
  );
}
