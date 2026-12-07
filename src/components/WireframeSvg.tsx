import { THEME_PALETTES, type ThemeMode } from '../lib/tokens';

interface WireframeSvgProps {
  id: string;
  theme: ThemeMode;
  showAnnotations: boolean;
  showGrid: boolean;
}

interface Callout {
  n: number;
  x: number;
  y: number;
  label: string;
}

function CalloutPin({ c, accent, accentText }: { c: Callout; accent: string; accentText: string }) {
  return (
    <g>
      <circle cx={c.x} cy={c.y} r="9" fill={accent} />
      <text
        x={c.x}
        y={c.y + 3.5}
        textAnchor="middle"
        fontSize="10"
        fontWeight="600"
        fill={accentText}
        fontFamily="IBM Plex Mono, monospace"
      >
        {c.n}
      </text>
    </g>
  );
}

export function getWireframeCallouts(id: string): Callout[] {
  switch (id) {
    case 'main-window':
      return [
        { n: 1, x: 345, y: 20, label: 'Native system menu bar (File, Edit, View, VM, Tools, Window, Help) · 24 px height' },
        { n: 2, x: 615, y: 47, label: 'Compact 28 px toolbar with 16 px single-stroke VM icons (Power, Snapshot, Full Screen, Keys, Settings)' },
        { n: 3, x: 205, y: 112, label: '220 px library tree: search, filter, favorites, folders, state glyph + text (never color alone)' },
        { n: 4, x: 878, y: 164, label: 'Home tab: plain Recent VMs table + Host status table — zero hero banner or decorative KPI cards' },
        { n: 5, x: 878, y: 388, label: 'Dockable panels: Snapshots, Performance, Devices, Logs, Network inspector' },
        { n: 6, x: 878, y: 519, label: '24 px status bar: host CPU/RAM, active VM state, guest tools health, cancellable tasks' },
      ];
    case 'console':
      return [
        { n: 1, x: 250, y: 42, label: 'Console bar: Power controls, Snapshot, Scaling mode (Fit / Stretch / Integer / 1:1), Special Keys, Full Screen' },
        { n: 2, x: 480, y: 74, label: 'Explicit input capture hint bar: "Input captured — press Right Ctrl to release"' },
        { n: 3, x: 480, y: 245, label: 'GPU-presented framebuffer (Direct3D / Vulkan), < 1 frame latency path, HiDPI aware' },
        { n: 4, x: 755, y: 112, label: 'Special-keys menu: Ctrl+Alt+Del, Ctrl+Alt+F1..F7, PrintScreen, configurable host key' },
        { n: 5, x: 290, y: 516, label: 'Live guest telemetry from romi-agent: IP address, hostname, OS, tools version, clipboard mode' },
      ];
    case 'vm-settings':
      return [
        { n: 1, x: 110, y: 58, label: 'Live search input filters categories and individual setting rows' },
        { n: 2, x: 110, y: 175, label: 'Left hardware category list (200 px) with 1 px hairline separator and crimson selection bar' },
        { n: 3, x: 560, y: 145, label: 'Restart-required marker paired with warning triangle icon + explicit text' },
        { n: 4, x: 560, y: 270, label: 'Inline validation explains what happened, why, and how to resolve (no modal alerts)' },
        { n: 5, x: 760, y: 472, label: 'Per-setting reset affordance + predictable desktop dialog footer (Reset page, Cancel, Apply, OK)' },
      ];
    case 'network-editor':
      return [
        { n: 1, x: 460, y: 120, label: 'Visual L2/L3 topology schematic showing Host uplink, User-mode NAT switch, and isolated Lab VLANs' },
        { n: 2, x: 460, y: 265, label: 'Dense virtual network table: Name, Mode, Subnet, DHCP, VLAN, Conditioning, Capture status' },
        { n: 3, x: 250, y: 390, label: 'DHCP range, DNS proxy & lab override, plus TCP/UDP port-forward rule editor' },
        { n: 4, x: 690, y: 390, label: 'Per-adapter conditioning (bandwidth, latency, jitter, loss) and pcapng capture toggle' },
      ];
    case 'snapshot-manager':
      return [
        { n: 1, x: 250, y: 170, label: 'Branching Copy-on-Write snapshot tree with active "Current state" node' },
        { n: 2, x: 670, y: 135, label: 'Selected snapshot 16:10 framebuffer thumbnail, capture type (Disk-only / Full state), and delta size' },
        { n: 3, x: 670, y: 335, label: 'Constant-time actions: Take Snapshot, Revert (< 1 s lazy RAM), Linked Clone, Instant Clone, Live Merge' },
        { n: 4, x: 250, y: 445, label: 'Lab safety switch: Revert to baseline snapshot automatically on VM power off' },
      ];
    case 'new-vm-wizard':
      return [
        { n: 1, x: 140, y: 110, label: '4-step Easy Install flow (<= 4 user actions from OS choice to booted desktop)' },
        { n: 2, x: 495, y: 115, label: 'Mode selector: Easy Install (unattended cloud-init / answer file) vs Custom hardware' },
        { n: 3, x: 495, y: 245, label: 'Signed OS catalog manifest with official upstream ISO URLs & SHA-256 verification (no bundled ISOs/keys)' },
        { n: 4, x: 495, y: 388, label: 'Strict Isolation lab preset checkbox (disables clipboard, shared folders, agent, and host network)' },
      ];
    case 'preferences':
      return [
        { n: 1, x: 125, y: 145, label: 'Preferences categories: General, Appearance, Input, Storage, Privacy, API & Daemon' },
        { n: 2, x: 520, y: 130, label: 'Theme (System / Light / Dark / High Contrast) and Density (Comfortable 28 px / Compact 24 px)' },
        { n: 3, x: 520, y: 248, label: 'Opt-in heart pulse setting (off by default); respects OS prefers-reduced-motion' },
        { n: 4, x: 520, y: 365, label: 'Privacy section: zero telemetry; update checks and crash reports disabled by default and disclosed' },
      ];
    case 'about':
      return [
        { n: 1, x: 460, y: 92, label: 'Small custom vector Romi heart mark (never emoji font)' },
        { n: 2, x: 460, y: 150, label: 'Plain initials monogram ("SS") or supplied photo — never AI-generated avatar' },
        { n: 3, x: 460, y: 222, label: 'Exact Section 4 name, headline, and verbatim bio — zero product description or version text' },
        { n: 4, x: 460, y: 330, label: 'Optional about.toml fields: completely hidden when empty (no placeholder text, no cards, no badges)' },
        { n: 5, x: 460, y: 425, label: 'Exact footer: © 2026 Syed Hamza Ali Shah (Version & Licenses lives in Help -> Version and Licenses)' },
      ];
    default:
      return [];
  }
}

export function WireframeSvg({ id, theme, showAnnotations, showGrid }: WireframeSvgProps) {
  const t = THEME_PALETTES[theme];
  const callouts = getWireframeCallouts(id);
  const fontUi = 'IBM Plex Sans, Segoe UI, system-ui, sans-serif';
  const fontMono = 'IBM Plex Mono, Cascadia Mono, monospace';

  const renderGridOverlay = () =>
    showGrid ? (
      <g opacity="0.22" pointerEvents="none">
        <defs>
          <pattern id={`grid-${id}`} width="16" height="16" patternUnits="userSpaceOnUse">
            <path d="M 16 0 L 0 0 0 16" fill="none" stroke={t.accent} strokeWidth="0.5" />
          </pattern>
        </defs>
        <rect x="0" y="0" width="920" height="540" fill={`url(#grid-${id})`} />
      </g>
    ) : null;

  const renderContent = () => {
    switch (id) {
      case 'main-window':
        return (
          <g>
            {/* Window frame */}
            <rect x="12" y="8" width="896" height="524" rx="3" fill={t.bgSurface} stroke={t.borderStrong} strokeWidth="1" />
            {/* Native Menu bar (24px) */}
            <rect x="12" y="8" width="896" height="24" rx="2" fill={t.bgSubtle} stroke={t.border} strokeWidth="1" />
            {[
              { label: 'File', x: 24 },
              { label: 'Edit', x: 60 },
              { label: 'View', x: 98 },
              { label: 'VM', x: 142 },
              { label: 'Tools', x: 178 },
              { label: 'Window', x: 224 },
              { label: 'Help', x: 282 },
            ].map((m) => (
              <text key={m.label} x={m.x} y="24" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>
                {m.label}
              </text>
            ))}
            <text x="894" y="24" textAnchor="end" fontSize="10" fill={t.textMuted} fontFamily={fontMono}>
              Romi · romid connected
            </text>
            {/* Compact Toolbar (28px) */}
            <rect x="12" y="32" width="896" height="30" fill={t.bgSurface} stroke={t.border} strokeWidth="1" />
            {['Power On', 'Suspend', 'Power Off', 'Snapshot', 'Full Screen', 'Send Keys', 'Settings'].map(
              (lbl, idx) => (
                <g key={lbl} transform={`translate(${22 + idx * 82}, 38)`}>
                  <rect
                    x="0"
                    y="0"
                    width="74"
                    height="18"
                    rx="2"
                    fill={idx === 0 ? t.accent : t.bgSubtle}
                    stroke={idx === 0 ? t.accent : t.border}
                    strokeWidth="1"
                  />
                  <text
                    x="37"
                    y="12.5"
                    textAnchor="middle"
                    fontSize="10"
                    fill={idx === 0 ? t.accentText : t.textPrimary}
                    fontFamily={fontUi}
                  >
                    {lbl}
                  </text>
                </g>
              )
            )}
            <rect x="742" y="38" width="154" height="18" rx="2" fill={t.bgCanvas} stroke={t.border} />
            <text x="750" y="50.5" fontSize="10" fill={t.textMuted} fontFamily={fontMono}>
              Ctrl+Shift+P Command...
            </text>

            {/* Left Library Tree (210px) */}
            <rect x="12" y="62" width="214" height="444" fill={t.bgCanvas} stroke={t.border} strokeWidth="1" />
            <rect x="20" y="70" width="198" height="22" rx="2" fill={t.bgSurface} stroke={t.border} />
            <text x="28" y="84" fontSize="10.5" fill={t.textMuted} fontFamily={fontUi}>
              Filter library (1,024 VMs)...
            </text>
            <text x="22" y="110" fontSize="10" fontWeight="600" fill={t.textSecondary} fontFamily={fontUi}>
              Favorites
            </text>
            {[
              { name: 'ubuntu-24.04-dev', state: 'Running', y: 126, selected: true, color: t.statusDone },
              { name: 'win11-24h2-test', state: 'Suspended', y: 150, selected: false, color: t.statusProgress },
              { name: 'lab-malware-iso', state: 'Powered off', y: 174, selected: false, color: t.textMuted },
            ].map((vm) => (
              <g key={vm.name}>
                {vm.selected && (
                  <rect x="13" y={vm.y - 13} width="212" height="22" fill={t.bgSelected} />
                )}
                {vm.selected && <rect x="13" y={vm.y - 13} width="2.5" height="22" fill={t.accent} />}
                <text x="24" y={vm.y + 1} fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>
                  {vm.name}
                </text>
                <text x="214" y={vm.y + 1} textAnchor="end" fontSize="9.5" fill={vm.color} fontFamily={fontMono}>
                  {vm.state}
                </text>
              </g>
            ))}
            <text x="22" y="206" fontSize="10" fontWeight="600" fill={t.textSecondary} fontFamily={fontUi}>
              Folders
            </text>
            <text x="24" y="224" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>
              ▸ Security Research Labs (6)
            </text>
            <text x="24" y="244" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>
              ▸ Windows Targets (4)
            </text>
            <text x="24" y="264" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>
              ▸ Linux CI Images (12)
            </text>

            {/* Center Workspace Tabs */}
            <rect x="226" y="62" width="682" height="26" fill={t.bgSubtle} stroke={t.border} />
            <rect x="226" y="62" width="108" height="26" fill={t.bgSurface} stroke={t.border} />
            <rect x="226" y="62" width="108" height="2" fill={t.accent} />
            <text x="242" y="79" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Home
            </text>
            <text x="348" y="79" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>
              ubuntu-24.04-dev (Console)  ×
            </text>
            <text x="530" y="79" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>
              win11-24h2-test  ×
            </text>

            {/* Home Tab Content (Plain Lists & Tables, NO Hero Banner) */}
            <text x="242" y="109" fontSize="12.5" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Workspace Actions
            </text>
            {['New Virtual Machine...', 'Open VM (.romi.toml)...', 'Import Disk / OVA...', 'Virtual Network Editor'].map(
              (act, idx) => (
                <g key={act} transform={`translate(${242 + idx * 162}, 118)`}>
                  <rect
                    x="0"
                    y="0"
                    width="154"
                    height="24"
                    rx="2"
                    fill={idx === 0 ? t.accent : t.bgSubtle}
                    stroke={idx === 0 ? t.accent : t.border}
                  />
                  <text
                    x="77"
                    y="15.5"
                    textAnchor="middle"
                    fontSize="10.5"
                    fill={idx === 0 ? t.accentText : t.textPrimary}
                    fontFamily={fontUi}
                  >
                    {act}
                  </text>
                </g>
              )
            )}

            {/* Recent VMs Table */}
            <text x="242" y="166" fontSize="12.5" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Recent Virtual Machines
            </text>
            <rect x="242" y="174" width="650" height="22" fill={t.bgSubtle} stroke={t.border} />
            {[
              { label: 'Name', x: 250 },
              { label: 'State', x: 390 },
              { label: 'Guest OS', x: 474 },
              { label: 'vCPU / RAM', x: 594 },
              { label: 'Snapshots', x: 694 },
              { label: 'Guest IP', x: 760 },
            ].map((col) => (
              <text key={col.label} x={col.x} y="188.5" fontSize="10" fontWeight="600" fill={t.textSecondary} fontFamily={fontUi}>
                {col.label}
              </text>
            ))}
            {[
              ['ubuntu-24.04-dev', 'Running', 'Ubuntu 24.04 x64', '4 vCPU · 8 GB', '3', '192.168.88.14'],
              ['win11-24h2-test', 'Suspended', 'Windows 11 Pro', '8 vCPU · 16 GB', '5', '—'],
              ['freebsd-14-net', 'Powered off', 'FreeBSD 14.1', '2 vCPU · 4 GB', '1', '—'],
            ].map((row, idx) => (
              <g key={row[0]} transform={`translate(242, ${196 + idx * 24})`}>
                <rect x="0" y="0" width="650" height="24" fill={t.bgSurface} stroke={t.border} />
                <text x="8" y="15.5" fontSize="10.5" fill={t.textPrimary} fontFamily={fontUi}>{row[0]}</text>
                <text x="148" y="15.5" fontSize="10" fill={idx === 0 ? t.statusDone : t.textSecondary} fontFamily={fontMono}>{row[1]}</text>
                <text x="232" y="15.5" fontSize="10.5" fill={t.textSecondary} fontFamily={fontUi}>{row[2]}</text>
                <text x="352" y="15.5" fontSize="10" fill={t.textPrimary} fontFamily={fontMono}>{row[3]}</text>
                <text x="458" y="15.5" fontSize="10" fill={t.textPrimary} fontFamily={fontMono}>{row[4]}</text>
                <text x="518" y="15.5" fontSize="10" fill={t.textMuted} fontFamily={fontMono}>{row[5]}</text>
              </g>
            ))}

            {/* Host Status Table */}
            <text x="242" y="294" fontSize="12.5" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Host Environment Summary
            </text>
            <rect x="242" y="302" width="650" height="58" fill={t.bgCanvas} stroke={t.border} />
            <text x="254" y="322" fontSize="10.5" fill={t.textSecondary} fontFamily={fontMono}>
              Backend: KVM (/dev/kvm) · Host CPU: 16c/32t · Free RAM: 41.2 / 64.0 GB
            </text>
            <text x="254" y="344" fontSize="10.5" fill={t.textSecondary} fontFamily={fontMono}>
              Storage Pool: /var/lib/romi (842 GB free) · Running VMs: 1 · Active Tasks: 0
            </text>

            {/* Dockable Bottom Panel */}
            <rect x="226" y="376" width="682" height="130" fill={t.bgSurface} stroke={t.border} />
            <rect x="226" y="376" width="682" height="24" fill={t.bgSubtle} stroke={t.border} />
            {['Snapshots', 'Performance', 'Devices', 'Logs', 'Network Inspector'].map((tab, idx) => (
              <g key={tab} transform={`translate(${234 + idx * 110}, 376)`}>
                <text
                  x="0"
                  y="15.5"
                  fontSize="10.5"
                  fontWeight={idx === 3 ? '600' : '400'}
                  fill={idx === 3 ? t.accent : t.textSecondary}
                  fontFamily={fontUi}
                >
                  {tab}
                </text>
              </g>
            ))}
            <text x="238" y="420" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>
              18:14:02.114 [romi-vmm:ubuntu-24.04-dev] sandbox=seccomp+landlock+userns active
            </text>
            <text x="238" y="438" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>
              18:14:02.890 [romi-disk] opened root.rvd (v1, clusters=64KiB, blake3=ok, zstd=on)
            </text>
            <text x="238" y="456" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>
              18:14:04.205 [romi-agent] channel=serial0 authenticated=v1 tools=0.1.0 ip=192.168.88.14
            </text>
            <text x="238" y="474" fontSize="10" fill={t.textMuted} fontFamily={fontMono}>
              18:14:05.002 [romi-net] nat0 lease 192.168.88.14/24 assigned to 52:54:00:1a:2b:3c
            </text>

            {/* Bottom Status Bar */}
            <rect x="12" y="506" width="896" height="26" fill={t.bgSubtle} stroke={t.border} />
            <text x="24" y="523" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>
              Host CPU 11% · Host RAM 22.8/64 GB  |  VM: Running  |  Tools: Healthy (v0.1.0)  |  Tasks: 0
            </text>
          </g>
        );

      case 'console':
        return (
          <g>
            <rect x="12" y="8" width="896" height="524" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
            <rect x="12" y="8" width="896" height="24" fill={t.bgSubtle} stroke={t.border} />
            <text x="24" y="24" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>
              File     Edit     View     VM     Tools     Window     Help
            </text>
            {/* Console Toolbar */}
            <rect x="12" y="32" width="896" height="30" fill={t.bgSurface} stroke={t.border} />
            {['Suspend', 'Power Off', 'Reset', 'Snapshot', 'Scale: Fit ▾', 'Monitor 1/1', 'Special Keys ▾', 'Full Screen'].map(
              (btn, idx) => (
                <g key={btn} transform={`translate(${20 + idx * 96}, 38)`}>
                  <rect x="0" y="0" width="88" height="18" rx="2" fill={t.bgSubtle} stroke={t.border} />
                  <text x="44" y="12.5" textAnchor="middle" fontSize="10" fill={t.textPrimary} fontFamily={fontUi}>
                    {btn}
                  </text>
                </g>
              )
            )}
            {/* Visible Input Capture Hint Bar */}
            <rect x="12" y="62" width="896" height="24" fill={t.bgSelected} stroke={t.border} />
            <text x="460" y="78" textAnchor="middle" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Input captured by ubuntu-24.04-dev — Press Right Ctrl to release pointer and keyboard
            </text>

            {/* Guest Display Surface */}
            <rect x="28" y="96" width="864" height="400" fill="#101214" stroke={t.borderStrong} />
            <text x="48" y="124" fontSize="11" fill="#D5D8DE" fontFamily={fontMono}>
              Ubuntu 24.04.1 LTS romi-guest ttyS0 · 1920×1080 @ 60 Hz · Direct3D / Vulkan Surface
            </text>
            <text x="48" y="150" fontSize="10.5" fill="#9FA6B2" fontFamily={fontMono}>
              [    0.000000] Linux version 6.8.0-romi (x86_64)
            </text>
            <text x="48" y="168" fontSize="10.5" fill="#9FA6B2" fontFamily={fontMono}>
              [    0.142108] nvme0: pci 0000:00:04.0 Romi NVMe Controller (queue depth 32)
            </text>
            <text x="48" y="186" fontSize="10.5" fill="#9FA6B2" fontFamily={fontMono}>
              [    0.198420] e1000e 0000:00:05.0 eth0: Link is Up 1000 Mbps Full Duplex
            </text>
            <text x="48" y="204" fontSize="10.5" fill="#7CE0A0" fontFamily={fontMono}>
              syed@romi-guest:~$ uname -srm && ip -brief addr show eth0
            </text>
            <text x="48" y="222" fontSize="10.5" fill="#E5E7EB" fontFamily={fontMono}>
              Linux 6.8.0-45-generic x86_64
            </text>
            <text x="48" y="240" fontSize="10.5" fill="#E5E7EB" fontFamily={fontMono}>
              eth0             UP             192.168.88.14/24 fe80::5054:ff:fe1a:2b3c/64
            </text>

            {/* Special Keys Popover Example */}
            <rect x="650" y="96" width="186" height="118" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
            {['Send Ctrl+Alt+Del', 'Send Ctrl+Alt+F1', 'Send Ctrl+Alt+F2', 'Send PrintScreen', 'Configure Host Key...'].map(
              (item, idx) => (
                <g key={item} transform={`translate(658, ${114 + idx * 21})`}>
                  <text x="4" y="0" fontSize="10.5" fill={t.textPrimary} fontFamily={fontUi}>{item}</text>
                </g>
              )
            )}

            {/* Status Bar */}
            <rect x="12" y="506" width="896" height="26" fill={t.bgSubtle} stroke={t.border} />
            <text x="24" y="523" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>
              Guest IP: 192.168.88.14 · Tools: v0.1.0 (Healthy) · Clipboard: Bidirectional · Latency: &lt; 1 frame · Snapshots: 3
            </text>
          </g>
        );

      case 'vm-settings':
        return (
          <g>
            <rect x="46" y="16" width="828" height="508" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
            <rect x="46" y="16" width="828" height="30" fill={t.bgSubtle} stroke={t.border} />
            <text x="60" y="35" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              VM Settings — win11-24h2-test
            </text>
            {/* Left category column */}
            <rect x="46" y="46" width="204" height="432" fill={t.bgCanvas} stroke={t.border} />
            <rect x="56" y="56" width="184" height="24" rx="2" fill={t.bgSurface} stroke={t.border} />
            <text x="64" y="72" fontSize="10.5" fill={t.textMuted} fontFamily={fontUi}>
              Search settings...
            </text>
            {[
              'General',
              'CPU & Topology',
              'Memory',
              'Firmware & vTPM 2.0',
              'Storage (NVMe / AHCI)',
              'Network Adapters',
              'Display & Monitors',
              'USB (xHCI)',
              'Shared Folders',
              'Isolation & Security',
            ].map((cat, idx) => (
              <g key={cat} transform={`translate(47, ${94 + idx * 28})`}>
                {idx === 1 && <rect x="0" y="0" width="202" height="26" fill={t.bgSelected} />}
                {idx === 1 && <rect x="0" y="0" width="2.5" height="26" fill={t.accent} />}
                <text
                  x="14"
                  y="17"
                  fontSize="11"
                  fontWeight={idx === 1 ? '600' : '400'}
                  fill={t.textPrimary}
                  fontFamily={fontUi}
                >
                  {cat}
                </text>
              </g>
            ))}

            {/* Right form surface */}
            <text x="270" y="74" fontSize="13" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              CPU &amp; Topology
            </text>
            <line x1="270" y1="84" x2="854" y2="84" stroke={t.border} />

            {/* Field 1 */}
            <text x="270" y="112" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>vCPU Count</text>
            <rect x="430" y="96" width="100" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="440" y="112" fontSize="11" fill={t.textPrimary} fontFamily={fontMono}>8</text>
            <text x="544" y="112" fontSize="10" fill={t.textMuted} fontFamily={fontUi}>Host has 16 physical cores · Reset</text>

            {/* Field 2 with Restart-Required Marker */}
            <text x="270" y="150" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>Topology</text>
            <rect x="430" y="134" width="210" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="440" y="150" fontSize="11" fill={t.textPrimary} fontFamily={fontMono}>1 socket · 4 cores · 2 threads</text>
            <text x="654" y="150" fontSize="10" fontWeight="600" fill={t.statusProgress} fontFamily={fontUi}>
              ▲ Restart required
            </text>

            {/* Field 3 */}
            <text x="270" y="188" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>CPU Model &amp; Masks</text>
            <rect x="430" y="172" width="260" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="440" y="188" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>Host-like (x86-64-v3, hide hypervisor bit off)</text>

            {/* Field 4 with Inline Validation Error */}
            <text x="270" y="232" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>CPU Affinity Mask</text>
            <rect x="430" y="216" width="260" height="24" rx="2" fill={t.bgSurface} stroke={t.statusBlocked} strokeWidth="1.5" />
            <text x="440" y="232" fontSize="11" fill={t.textPrimary} fontFamily={fontMono}>0-35</text>
            <rect x="430" y="246" width="420" height="44" rx="2" fill={t.bgSelected} stroke={t.statusBlocked} />
            <text x="440" y="263" fontSize="10.5" fontWeight="600" fill={t.statusBlocked} fontFamily={fontUi}>
              × Invalid affinity range: core 35 exceeds host logical core limit (0–31).
            </text>
            <text x="440" y="279" fontSize="10" fill={t.textSecondary} fontFamily={fontUi}>
              Enter core indices within 0–31 or clear the field to allow OS scheduling.
            </text>

            {/* Field 5 */}
            <rect x="430" y="310" width="14" height="14" rx="2" fill={t.accent} />
            <text x="452" y="321" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>
              Enable nested virtualization (supported by host KVM/WHP backend)
            </text>

            {/* Dialog Footer */}
            <rect x="46" y="478" width="828" height="46" fill={t.bgSubtle} stroke={t.border} />
            <rect x="60" y="489" width="96" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="108" y="505" textAnchor="middle" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>Reset page</text>
            {[
              { label: 'Cancel', x: 626, primary: false },
              { label: 'Apply', x: 706, primary: false },
              { label: 'OK', x: 786, primary: true },
            ].map((b) => (
              <g key={b.label} transform={`translate(${b.x}, 489)`}>
                <rect
                  x="0"
                  y="0"
                  width="72"
                  height="24"
                  rx="2"
                  fill={b.primary ? t.accent : t.bgSurface}
                  stroke={b.primary ? t.accent : t.borderStrong}
                />
                <text
                  x="36"
                  y="16"
                  textAnchor="middle"
                  fontSize="11"
                  fill={b.primary ? t.accentText : t.textPrimary}
                  fontFamily={fontUi}
                >
                  {b.label}
                </text>
              </g>
            ))}
          </g>
        );

      case 'network-editor':
        return (
          <g>
            <rect x="20" y="12" width="880" height="516" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
            <rect x="20" y="12" width="880" height="28" fill={t.bgSubtle} stroke={t.border} />
            <text x="34" y="30" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Virtual Network Editor
            </text>
            <text x="886" y="30" textAnchor="end" fontSize="10.5" fill={t.textSecondary} fontFamily={fontUi}>
              Import .romi-net.toml  ·  Export  ·  Add Network
            </text>

            {/* Topology Schematic */}
            <rect x="34" y="50" width="852" height="140" fill={t.bgCanvas} stroke={t.border} />
            <text x="46" y="68" fontSize="10.5" fontWeight="600" fill={t.textSecondary} fontFamily={fontUi}>
              Topology Schematic (Unprivileged User-Mode Switch &amp; NAT)
            </text>
            {/* Nodes */}
            <rect x="64" y="88" width="144" height="44" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="136" y="108" textAnchor="middle" fontSize="10.5" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>Host Uplink (eth0)</text>
            <text x="136" y="122" textAnchor="middle" fontSize="9.5" fill={t.textMuted} fontFamily={fontMono}>romi-helper TAP/NDIS</text>

            <line x1="208" y1="110" x2="296" y2="110" stroke={t.borderStrong} strokeWidth="1.5" />

            <rect x="296" y="84" width="190" height="52" rx="2" fill={t.bgSelected} stroke={t.accent} />
            <text x="391" y="106" textAnchor="middle" fontSize="10.5" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>romi-nat0 (User-Mode NAT)</text>
            <text x="391" y="122" textAnchor="middle" fontSize="9.5" fill={t.textSecondary} fontFamily={fontMono}>192.168.88.0/24 · DHCP+DNS</text>

            <line x1="486" y1="100" x2="574" y2="92" stroke={t.borderStrong} strokeWidth="1.5" />
            <line x1="486" y1="120" x2="574" y2="136" stroke={t.borderStrong} strokeWidth="1.5" />

            <rect x="574" y="74" width="136" height="32" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="642" y="94" textAnchor="middle" fontSize="10" fill={t.textPrimary} fontFamily={fontMono}>ubuntu-24.04 (.14)</text>

            <rect x="574" y="122" width="136" height="32" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="642" y="142" textAnchor="middle" fontSize="10" fill={t.textPrimary} fontFamily={fontMono}>win11-24h2 (.19)</text>

            <rect x="742" y="84" width="128" height="52" rx="2" fill={t.bgSurface} stroke={t.border} strokeDasharray="3 2" />
            <text x="806" y="106" textAnchor="middle" fontSize="10" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>lab-vlan40</text>
            <text x="806" y="122" textAnchor="middle" fontSize="9.5" fill={t.textMuted} fontFamily={fontMono}>Isolated · No Egress</text>

            {/* Networks Table */}
            <rect x="34" y="202" width="852" height="22" fill={t.bgSubtle} stroke={t.border} />
            {[
              { label: 'Network', x: 44 },
              { label: 'Mode', x: 146 },
              { label: 'Subnet', x: 240 },
              { label: 'DHCP', x: 376 },
              { label: 'VLAN', x: 480 },
              { label: 'Conditioning', x: 538 },
              { label: 'Capture', x: 664 },
            ].map((col) => (
              <text key={col.label} x={col.x} y="217" fontSize="10" fontWeight="600" fill={t.textSecondary} fontFamily={fontUi}>
                {col.label}
              </text>
            ))}
            {[
              ['romi-nat0', 'NAT (user)', '192.168.88.0/24', '.10–.250', '—', 'None', 'Idle', true],
              ['romi-br0', 'Bridged', 'Physical L2', 'External', '—', 'None', 'Idle', false],
              ['lab-vlan40', 'LAN Segment', '10.40.0.0/24', '.10–.100', '40', '25ms / 0.5% loss', 'pcapng ON', false],
            ].map((row, idx) => (
              <g key={String(row[0])} transform={`translate(34, ${224 + idx * 24})`}>
                <rect x="0" y="0" width="852" height="24" fill={row[7] ? t.bgSelected : t.bgSurface} stroke={t.border} />
                <text x="10" y="15.5" fontSize="10.5" fill={t.textPrimary} fontFamily={fontMono}>{row[0]}</text>
                <text x="112" y="15.5" fontSize="10.5" fill={t.textSecondary} fontFamily={fontUi}>{row[1]}</text>
                <text x="206" y="15.5" fontSize="10" fill={t.textPrimary} fontFamily={fontMono}>{row[2]}</text>
                <text x="342" y="15.5" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>{row[3]}</text>
                <text x="446" y="15.5" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>{row[4]}</text>
                <text x="504" y="15.5" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>{row[5]}</text>
                <text x="630" y="15.5" fontSize="10" fill={idx === 2 ? t.accent : t.textMuted} fontFamily={fontMono}>{row[6]}</text>
              </g>
            ))}

            {/* Bottom Split: DHCP/Port Forward + Conditioning */}
            <rect x="34" y="312" width="418" height="162" fill={t.bgCanvas} stroke={t.border} />
            <text x="46" y="332" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              DHCP, DNS &amp; Port Forwarding (romi-nat0)
            </text>
            <text x="46" y="356" fontSize="10.5" fill={t.textSecondary} fontFamily={fontMono}>
              Gateway: 192.168.88.1   DNS Proxy: Enabled (allow-list: off)
            </text>
            <text x="46" y="382" fontSize="10.5" fill={t.textPrimary} fontFamily={fontMono}>
              TCP  127.0.0.1:2222  -&gt;  192.168.88.14:22   (SSH)
            </text>
            <text x="46" y="402" fontSize="10.5" fill={t.textPrimary} fontFamily={fontMono}>
              TCP  127.0.0.1:8080  -&gt;  192.168.88.14:80   (HTTP Lab)
            </text>

            <rect x="468" y="312" width="418" height="162" fill={t.bgCanvas} stroke={t.border} />
            <text x="480" y="332" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Link Conditioning &amp; Packet Capture
            </text>
            <text x="480" y="358" fontSize="10.5" fill={t.textSecondary} fontFamily={fontMono}>
              Bandwidth cap: Unlimited   Latency: 0 ms   Jitter: 0 ms
            </text>
            <text x="480" y="382" fontSize="10.5" fill={t.textSecondary} fontFamily={fontMono}>
              Packet loss: 0.0%          Egress allow-list: None
            </text>
            <rect x="480" y="406" width="150" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="555" y="422" textAnchor="middle" fontSize="10.5" fill={t.textPrimary} fontFamily={fontUi}>
              Start pcapng capture
            </text>

            <rect x="20" y="484" width="880" height="44" fill={t.bgSubtle} stroke={t.border} />
            <rect x="810" y="494" width="76" height="24" rx="2" fill={t.accent} />
            <text x="848" y="510" textAnchor="middle" fontSize="11" fill={t.accentText} fontFamily={fontUi}>Apply</text>
          </g>
        );

      case 'snapshot-manager':
        return (
          <g>
            <rect x="28" y="14" width="864" height="512" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
            <rect x="28" y="14" width="864" height="28" fill={t.bgSubtle} stroke={t.border} />
            <text x="42" y="32" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Snapshot Manager — ubuntu-24.04-dev (.rvd CoW Chain)
            </text>

            {/* Left Tree Pane */}
            <rect x="28" y="42" width="456" height="436" fill={t.bgCanvas} stroke={t.border} />
            <text x="44" y="64" fontSize="11" fontWeight="600" fill={t.textSecondary} fontFamily={fontUi}>
              Snapshot Tree (5 states · Total CoW delta: 1.42 GB)
            </text>

            {/* Tree branches */}
            <line x1="80" y1="108" x2="80" y2="294" stroke={t.borderStrong} strokeWidth="1.5" />
            <line x1="80" y1="226" x2="128" y2="226" stroke={t.borderStrong} strokeWidth="1.5" />
            <line x1="128" y1="226" x2="128" y2="352" stroke={t.borderStrong} strokeWidth="1.5" />

            {[
              { x: 64, y: 84, title: 'Clean OS Install', meta: 'Disk-only · 142 ms · 0 B delta', active: false },
              { x: 64, y: 152, title: 'Pre-kernel patch (Full State)', meta: 'Disk + 8 GB lazy RAM · 412 MB delta', active: true },
              { x: 112, y: 212, title: 'Fuzzing Harness Branch', meta: 'Full state · 288 MB delta', active: false },
              { x: 64, y: 280, title: 'Driver Regression Check', meta: 'Disk-only · 118 ms · 190 MB delta', active: false },
              { x: 112, y: 338, title: 'You are here (Running)', meta: 'Active CoW layer · 530 MB dirty', active: false, current: true },
            ].map((node) => (
              <g key={node.title} transform={`translate(${node.x}, ${node.y})`}>
                <rect
                  x="0"
                  y="0"
                  width="320"
                  height="44"
                  rx="2"
                  fill={node.active ? t.bgSelected : t.bgSurface}
                  stroke={node.active || node.current ? t.accent : t.borderStrong}
                  strokeWidth={node.active ? 1.5 : 1}
                />
                <text x="12" y="18" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
                  {node.title}
                </text>
                <text x="12" y="34" fontSize="9.5" fill={t.textSecondary} fontFamily={fontMono}>
                  {node.meta}
                </text>
              </g>
            ))}

            {/* Auto-revert lab flag */}
            <rect x="44" y="432" width="420" height="32" rx="2" fill={t.bgSurface} stroke={t.border} />
            <rect x="56" y="442" width="12" height="12" rx="2" fill={t.accent} />
            <text x="76" y="452" fontSize="10.5" fill={t.textPrimary} fontFamily={fontUi}>
              Lab mode: automatically revert to "Clean OS Install" on power off
            </text>

            {/* Right Inspector Pane */}
            <text x="504" y="64" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Pre-kernel patch (Full State)
            </text>
            {/* 16:10 Thumbnail */}
            <rect x="504" y="76" width="368" height="148" fill="#121417" stroke={t.borderStrong} />
            <text x="688" y="152" textAnchor="middle" fontSize="10.5" fill="#9FA6B2" fontFamily={fontMono}>
              Captured Framebuffer Thumbnail (16:10)
            </text>

            <text x="504" y="246" fontSize="10.5" fill={t.textSecondary} fontFamily={fontMono}>
              Created: 2026-12-06 16:40:12 UTC · Format: .rvd v1 + lazy RAM
            </text>
            <text x="504" y="264" fontSize="10.5" fill={t.textSecondary} fontFamily={fontMono}>
              Disk delta: 412 MB (zstd) · Checksum: BLAKE3 verified
            </text>
            <rect x="504" y="278" width="368" height="50" rx="2" fill={t.bgCanvas} stroke={t.border} />
            <text x="514" y="298" fontSize="10.5" fill={t.textSecondary} fontFamily={fontUi}>
              Notes: Baseline state before testing custom eBPF seccomp profile.
            </text>

            {/* Action buttons */}
            {['Revert (< 1 s)', 'Linked Clone', 'Instant Clone', 'Live Merge / Delete'].map((act, idx) => (
              <g key={act} transform={`translate(${504 + (idx % 2) * 188}, ${344 + Math.floor(idx / 2) * 34})`}>
                <rect
                  x="0"
                  y="0"
                  width="180"
                  height="26"
                  rx="2"
                  fill={idx === 0 ? t.accent : t.bgSubtle}
                  stroke={idx === 0 ? t.accent : t.borderStrong}
                />
                <text
                  x="90"
                  y="17"
                  textAnchor="middle"
                  fontSize="10.5"
                  fill={idx === 0 ? t.accentText : t.textPrimary}
                  fontFamily={fontUi}
                >
                  {act}
                </text>
              </g>
            ))}

            <rect x="28" y="478" width="864" height="48" fill={t.bgSubtle} stroke={t.border} />
            <rect x="44" y="490" width="144" height="24" rx="2" fill={t.accent} />
            <text x="116" y="506" textAnchor="middle" fontSize="11" fill={t.accentText} fontFamily={fontUi}>Take Snapshot...</text>
            <rect x="804" y="490" width="72" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="840" y="506" textAnchor="middle" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>Close</text>
          </g>
        );

      case 'new-vm-wizard':
        return (
          <g>
            <rect x="64" y="18" width="792" height="504" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
            <rect x="64" y="18" width="792" height="28" fill={t.bgSubtle} stroke={t.border} />
            <text x="78" y="36" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              New Virtual Machine Wizard
            </text>

            {/* Step sidebar */}
            <rect x="64" y="46" width="184" height="430" fill={t.bgCanvas} stroke={t.border} />
            {['1. Install Mode', '2. OS & Source ISO', '3. Hardware & Disk', '4. Review & Create'].map((step, idx) => (
              <g key={step} transform={`translate(76, ${72 + idx * 36})`}>
                <rect
                  x="0"
                  y="0"
                  width="160"
                  height="26"
                  rx="2"
                  fill={idx === 1 ? t.bgSelected : 'transparent'}
                  stroke={idx === 1 ? t.accent : 'transparent'}
                />
                <text
                  x="10"
                  y="17"
                  fontSize="11"
                  fontWeight={idx === 1 ? '600' : '400'}
                  fill={idx === 1 ? t.textPrimary : t.textSecondary}
                  fontFamily={fontUi}
                >
                  {step}
                </text>
              </g>
            ))}

            {/* Right wizard form */}
            <text x="272" y="74" fontSize="13" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Install Mode &amp; Guest Source
            </text>
            <rect x="272" y="88" width="270" height="52" rx="2" fill={t.bgSelected} stroke={t.accent} />
            <text x="284" y="108" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              ● Easy Install (&lt;= 4 actions)
            </text>
            <text x="284" y="125" fontSize="10" fill={t.textSecondary} fontFamily={fontUi}>
              Unattended cloud-init / preseed / answer file
            </text>

            <rect x="556" y="88" width="276" height="52" rx="2" fill={t.bgCanvas} stroke={t.border} />
            <text x="568" y="108" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              ○ Custom Hardware
            </text>
            <text x="568" y="125" fontSize="10" fill={t.textSecondary} fontFamily={fontUi}>
              Full manual PCIe, firmware, and storage setup
            </text>

            <text x="272" y="168" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Signed OS Catalog Manifest (Official Upstream Mirrors · No Bundled ISOs or Keys)
            </text>
            <rect x="272" y="178" width="560" height="22" fill={t.bgSubtle} stroke={t.border} />
            {[
              { label: 'Distribution / Version', x: 282 },
              { label: 'Arch', x: 506 },
              { label: 'Unattended', x: 576 },
              { label: 'SHA-256 Manifest', x: 696 },
            ].map((col) => (
              <text key={col.label} x={col.x} y="193" fontSize="10" fontWeight="600" fill={t.textSecondary} fontFamily={fontUi}>
                {col.label}
              </text>
            ))}
            {[
              ['Ubuntu 24.04.1 LTS Desktop', 'x86-64', 'cloud-init', 'Verified (sig ok)', true],
              ['Debian 12.8 Bookworm', 'x86-64', 'preseed', 'Verified (sig ok)', false],
              ['Fedora 41 Workstation', 'x86-64', 'kickstart', 'Verified (sig ok)', false],
              ['Local ISO / Windows 11 Media...', 'x86-64', 'autounattend.xml', 'Compute local hash', false],
            ].map((row, idx) => (
              <g key={String(row[0])} transform={`translate(272, ${200 + idx * 28})`}>
                <rect x="0" y="0" width="560" height="28" fill={row[4] ? t.bgSelected : t.bgSurface} stroke={t.border} />
                <text x="10" y="18" fontSize="10.5" fill={t.textPrimary} fontFamily={fontUi}>{row[0]}</text>
                <text x="234" y="18" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>{row[1]}</text>
                <text x="304" y="18" fontSize="10" fill={t.textSecondary} fontFamily={fontMono}>{row[2]}</text>
                <text x="424" y="18" fontSize="10" fill={idx < 3 ? t.statusDone : t.textMuted} fontFamily={fontMono}>{row[3]}</text>
              </g>
            ))}

            {/* Strict isolation preset */}
            <rect x="272" y="348" width="560" height="62" rx="2" fill={t.bgCanvas} stroke={t.border} />
            <rect x="286" y="362" width="14" height="14" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="310" y="373" fontSize="11" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Apply Strict Isolation Lab Profile (Section 7.8)
            </text>
            <text x="310" y="392" fontSize="10" fill={t.textSecondary} fontFamily={fontUi}>
              Disables clipboard, drag-and-drop, shared folders, and guest agent; sets network to isolated + auto-revert on close.
            </text>

            {/* Footer */}
            <rect x="64" y="476" width="792" height="46" fill={t.bgSubtle} stroke={t.border} />
            <rect x="614" y="487" width="72" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="650" y="503" textAnchor="middle" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>Back</text>
            <rect x="694" y="487" width="72" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="730" y="503" textAnchor="middle" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>Cancel</text>
            <rect x="774" y="487" width="68" height="24" rx="2" fill={t.accent} />
            <text x="808" y="503" textAnchor="middle" fontSize="11" fill={t.accentText} fontFamily={fontUi}>Next</text>
          </g>
        );

      case 'preferences':
        return (
          <g>
            <rect x="64" y="18" width="792" height="504" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
            <rect x="64" y="18" width="792" height="28" fill={t.bgSubtle} stroke={t.border} />
            <text x="78" y="36" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Preferences
            </text>

            <rect x="64" y="46" width="184" height="430" fill={t.bgCanvas} stroke={t.border} />
            {['General', 'Appearance & Density', 'Input & Host Key', 'Storage & Memory', 'Privacy & Updates', 'Local API & Daemon'].map(
              (cat, idx) => (
                <g key={cat} transform={`translate(65, ${64 + idx * 30})`}>
                  {idx === 1 && <rect x="0" y="0" width="182" height="28" fill={t.bgSelected} />}
                  {idx === 1 && <rect x="0" y="0" width="2.5" height="28" fill={t.accent} />}
                  <text x="14" y="18" fontSize="11" fontWeight={idx === 1 ? '600' : '400'} fill={t.textPrimary} fontFamily={fontUi}>
                    {cat}
                  </text>
                </g>
              )
            )}

            <text x="272" y="74" fontSize="13" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Appearance, Density &amp; Privacy Defaults
            </text>
            <line x1="272" y1="84" x2="834" y2="84" stroke={t.border} />

            <text x="272" y="114" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>Color Theme</text>
            {['Follow System', 'Light', 'Dark', 'High Contrast'].map((opt, idx) => (
              <g key={opt} transform={`translate(${410 + idx * 102}, 98)`}>
                <rect
                  x="0"
                  y="0"
                  width="96"
                  height="24"
                  rx="2"
                  fill={idx === 0 ? t.bgSelected : t.bgSubtle}
                  stroke={idx === 0 ? t.accent : t.border}
                />
                <text x="48" y="16" textAnchor="middle" fontSize="10.5" fill={t.textPrimary} fontFamily={fontUi}>{opt}</text>
              </g>
            ))}

            <text x="272" y="156" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>Interface Density</text>
            <rect x="410" y="140" width="144" height="24" rx="2" fill={t.bgSelected} stroke={t.accent} />
            <text x="482" y="156" textAnchor="middle" fontSize="10.5" fill={t.textPrimary} fontFamily={fontUi}>Comfortable (28 px)</text>
            <rect x="562" y="140" width="134" height="24" rx="2" fill={t.bgSubtle} stroke={t.border} />
            <text x="629" y="156" textAnchor="middle" fontSize="10.5" fill={t.textPrimary} fontFamily={fontUi}>Compact (24 px)</text>

            <text x="272" y="198" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>Host Release Key</text>
            <rect x="410" y="182" width="160" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="420" y="198" fontSize="11" fill={t.textPrimary} fontFamily={fontMono}>Right Ctrl</text>

            {/* Opt-in motion */}
            <rect x="272" y="232" width="560" height="44" rx="2" fill={t.bgCanvas} stroke={t.border} />
            <rect x="286" y="247" width="14" height="14" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="308" y="258" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>
              Enable subtle heart pulse animation on active VM startup (opt-in; off by default)
            </text>

            {/* Privacy section */}
            <text x="272" y="310" fontSize="12" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Privacy &amp; Network Policy (Zero Telemetry)
            </text>
            <rect x="272" y="320" width="560" height="122" rx="2" fill={t.bgCanvas} stroke={t.border} />
            <text x="286" y="342" fontSize="10.5" fill={t.textSecondary} fontFamily={fontUi}>
              Romi makes zero background network requests unless you explicitly enable an option below.
            </text>
            <rect x="286" y="358" width="14" height="14" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="308" y="369" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>
              Check for signed Romi updates manually or weekly (disabled by default)
            </text>
            <rect x="286" y="384" width="14" height="14" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="308" y="395" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>
              Generate redacted crash report prompt before submission (disabled by default)
            </text>
            <text x="286" y="424" fontSize="10" fill={t.textMuted} fontFamily={fontMono}>
              Local API: 127.0.0.1 only · Token auth required · No wildcard CORS
            </text>

            <rect x="64" y="476" width="792" height="46" fill={t.bgSubtle} stroke={t.border} />
            <rect x="702" y="487" width="70" height="24" rx="2" fill={t.bgSurface} stroke={t.borderStrong} />
            <text x="737" y="503" textAnchor="middle" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>Cancel</text>
            <rect x="780" y="487" width="62" height="24" rx="2" fill={t.accent} />
            <text x="811" y="503" textAnchor="middle" fontSize="11" fill={t.accentText} fontFamily={fontUi}>Save</text>
          </g>
        );

      case 'about':
        return (
          <g>
            {/* Centered desktop About dialog (520x440) */}
            <rect x="200" y="42" width="520" height="456" rx="3" fill={t.bgSurface} stroke={t.borderStrong} />
            <rect x="200" y="42" width="520" height="28" fill={t.bgSubtle} stroke={t.border} />
            <text x="214" y="60" fontSize="11.5" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              About
            </text>

            {/* Small custom Romi vector heart mark */}
            <g transform="translate(448, 86) scale(0.38)">
              <path
                d="M18.5 23.5C15.8 27.6 15.5 34.4 18.8 41.2C22.2 48.1 29.4 54.4 36.2 57.5C38.4 58.5 40.9 57.4 42.3 55.4C47.8 47.6 50.8 39.2 49.4 30.8C48.4 24.7 44.6 20.6 39.6 19.6C35.8 18.9 32.5 20.6 30.4 22.8C27.5 19.8 21.8 18.6 18.5 23.5Z"
                fill={t.accent}
              />
            </g>

            {/* Plain initials monogram (no AI avatar) */}
            <rect x="434" y="124" width="52" height="52" rx="3" fill={t.bgSubtle} stroke={t.borderStrong} />
            <text x="460" y="156" textAnchor="middle" fontSize="16" fontWeight="600" fill={t.textPrimary} fontFamily={fontMono}>
              SS
            </text>

            {/* Exact Name, Headline, Verbatim Bio */}
            <text x="460" y="204" textAnchor="middle" fontSize="14" fontWeight="600" fill={t.textPrimary} fontFamily={fontUi}>
              Syed Hamza Ali Shah
            </text>
            <text x="460" y="224" textAnchor="middle" fontSize="11.5" fill={t.textSecondary} fontFamily={fontUi}>
              Software Engineer · Cybersecurity Researcher · and more
            </text>

            <line x1="248" y1="242" x2="672" y2="242" stroke={t.border} />

            <text x="460" y="268" textAnchor="middle" fontSize="12" fill={t.textPrimary} fontFamily={fontUi}>
              Syed Hamza Ali Shah is a software engineer and cybersecurity researcher,
            </text>
            <text x="460" y="286" textAnchor="middle" fontSize="12" fill={t.textPrimary} fontFamily={fontUi}>
              working across software development, security research, and more.
            </text>

            {/* Dashed documentation note showing optional about.toml behavior */}
            <rect x="248" y="312" width="424" height="58" rx="2" fill="none" stroke={t.border} strokeDasharray="4 3" />
            <text x="460" y="336" textAnchor="middle" fontSize="10.5" fill={t.textMuted} fontFamily={fontMono}>
              [Optional fields loaded from about.toml render here as plain lines]
            </text>
            <text x="460" y="354" textAnchor="middle" fontSize="10" fill={t.textMuted} fontFamily={fontUi}>
              Empty fields are omitted completely · No cards · No badges · No product info
            </text>

            <line x1="248" y1="406" x2="672" y2="406" stroke={t.border} />
            <text x="460" y="430" textAnchor="middle" fontSize="11" fill={t.textSecondary} fontFamily={fontUi}>
              © 2026 Syed Hamza Ali Shah.
            </text>

            <rect x="634" y="456" width="68" height="24" rx="2" fill={t.bgSubtle} stroke={t.borderStrong} />
            <text x="668" y="472" textAnchor="middle" fontSize="11" fill={t.textPrimary} fontFamily={fontUi}>Close</text>
          </g>
        );

      default:
        return null;
    }
  };

  return (
    <svg
      viewBox="0 0 920 540"
      className="w-full h-auto block select-none"
      role="img"
      aria-label={`Annotated M0 SVG wireframe: ${id}`}
    >
      <rect x="0" y="0" width="920" height="540" fill={t.bgCanvas} />
      {renderContent()}
      {renderGridOverlay()}
      {showAnnotations &&
        callouts.map((c) => (
          <CalloutPin key={c.n} c={c} accent={t.accent} accentText={t.accentText} />
        ))}
    </svg>
  );
}
