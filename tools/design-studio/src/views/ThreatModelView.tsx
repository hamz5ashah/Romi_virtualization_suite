import { SANDBOX_MATRIX, THREAT_SURFACES } from '../data/architecture';

export function ThreatModelView() {
  return (
    <div className="h-full overflow-y-auto p-4 space-y-5">
      <div className="pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <h2 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
          Threat Model v1 (docs/threat-model/v1.md · M0-03)
        </h2>
        <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
          Hostile-guest security posture, OS sandboxing controls (Linux and Windows), fuzzing targets, and zero-telemetry defaults.
        </p>
      </div>

      {/* Hostile Guest Surface Table */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          1. Hostile-Guest Attack Surfaces & Mandatory Mitigations
        </div>
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[12px]">
            <thead>
              <tr style={{ backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Surface</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Attack Vector</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Mitigation</th>
                <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Fuzz Targets</th>
                <th className="text-left font-medium px-3 py-1.5 border-b whitespace-nowrap" style={{ borderColor: 'var(--romi-border)' }}>Milestone</th>
              </tr>
            </thead>
            <tbody>
              {THREAT_SURFACES.map((row) => (
                <tr key={row.surface} className="border-b last:border-b-0 align-top" style={{ borderColor: 'var(--romi-border)' }}>
                  <td className="px-3 py-2 font-medium" style={{ color: 'var(--romi-text-primary)' }}>
                    {row.surface}
                  </td>
                  <td className="px-3 py-2" style={{ color: 'var(--romi-text-secondary)' }}>
                    <div>{row.vector}</div>
                    <div className="mt-1 text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
                      Impact: {row.impact}
                    </div>
                  </td>
                  <td className="px-3 py-2" style={{ color: 'var(--romi-text-primary)' }}>
                    {row.mitigation}
                  </td>
                  <td className="px-3 py-2 font-mono-romi text-[11.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                    {row.fuzzTarget}
                  </td>
                  <td className="px-3 py-2 font-mono-romi whitespace-nowrap" style={{ color: 'var(--romi-text-muted)' }}>
                    {row.milestone}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      {/* Sandbox Matrix */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          2. Per-VM OS Sandbox Controls (romi-vmm)
        </div>
        <table className="w-full border-collapse text-[12px]">
          <thead>
            <tr style={{ backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}>
              <th className="text-left font-medium px-3 py-1.5 border-b w-[180px]" style={{ borderColor: 'var(--romi-border)' }}>Control</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Linux (x86-64)</th>
              <th className="text-left font-medium px-3 py-1.5 border-b" style={{ borderColor: 'var(--romi-border)' }}>Windows 10/11 (x64)</th>
            </tr>
          </thead>
          <tbody>
            {SANDBOX_MATRIX.map((row) => (
              <tr key={row.control} className="border-b last:border-b-0 align-top" style={{ borderColor: 'var(--romi-border)' }}>
                <td className="px-3 py-2 font-medium" style={{ color: 'var(--romi-text-primary)' }}>{row.control}</td>
                <td className="px-3 py-2" style={{ color: 'var(--romi-text-secondary)' }}>{row.linux}</td>
                <td className="px-3 py-2" style={{ color: 'var(--romi-text-secondary)' }}>{row.windows}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      {/* Security & Privacy Defaults */}
      <section
        className="border rounded-[3px]"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div
          className="px-3 py-2 border-b text-[12.5px] font-semibold"
          style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
        >
          3. Mandatory Privacy, Cryptography & Supply-Chain Rules (Sections 6 & 9)
        </div>
        <div className="p-3 grid grid-cols-1 md:grid-cols-2 gap-3 text-[12px]">
          <div className="space-y-1.5" style={{ color: 'var(--romi-text-secondary)' }}>
            <div><strong style={{ color: 'var(--romi-text-primary)' }}>Zero telemetry:</strong> No analytics, crash dumps, or update pings without explicit user opt-in.</div>
            <div><strong style={{ color: 'var(--romi-text-primary)' }}>Unsafe budget:</strong> <span className="font-mono-romi">#![forbid(unsafe_code)]</span> on all Rust crates except tightly audited FFI in <span className="font-mono-romi">romi-hv</span> and OS sandbox wrappers.</div>
            <div><strong style={{ color: 'var(--romi-text-primary)' }}>Strict isolation profile:</strong> Single toggle disables clipboard, shared folders, guest agent, USB, and host networking for malware/security research VMs.</div>
          </div>
          <div className="space-y-1.5" style={{ color: 'var(--romi-text-secondary)' }}>
            <div><strong style={{ color: 'var(--romi-text-primary)' }}>Encryption:</strong> Per-VM AES-256-XTS for .rvd disks &amp; RAM snapshots; Argon2id KDF; OS keychain storage; keys locked in RAM and zeroized on drop.</div>
            <div><strong style={{ color: 'var(--romi-text-primary)' }}>Supply chain:</strong> <span className="font-mono-romi">tools/deny.toml</span> + <span className="font-mono-romi">.github/workflows/ci.yml</span> enforce <span className="font-mono-romi">cargo-deny</span>, <span className="font-mono-romi">cargo-audit</span>, vendoring, and CycloneDX SBOM generation.</div>
            <div><strong style={{ color: 'var(--romi-text-primary)' }}>Disclosure:</strong> Coordinated vulnerability disclosure policy documented in <span className="font-mono-romi">SECURITY.md</span>.</div>
          </div>
        </div>
      </section>
    </div>
  );
}
