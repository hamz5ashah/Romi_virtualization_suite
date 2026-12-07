export type FeatureStatus = 'Done (tested)' | 'In progress' | 'Planned' | 'Blocked';

export type MilestoneId = 'M0' | 'M1' | 'M2' | 'M3' | 'M4' | 'M5' | 'M6' | 'M7' | 'M8' | 'M9' | 'M10';

export interface StatusItem {
  id: string;
  milestone: MilestoneId;
  area: string;
  title: string;
  status: FeatureStatus;
  acceptanceTest: string;
  notes: string;
}

export interface StubEntry {
  marker: string;
  location: string;
  milestone: MilestoneId;
  blocker: string;
}

export interface WireframeSpec {
  id: string;
  title: string;
  sectionRef: string;
  summary: string;
  dimensions: string;
  keyElements: string[];
}

export type ApprovalState = 'pending' | 'approved' | 'revision';

export interface WireframeApproval {
  state: ApprovalState;
  note: string;
}

export const WIREFRAME_SPECS: WireframeSpec[] = [
  {
    id: 'main-window',
    title: 'Main Window',
    sectionRef: 'Section 10 · Main window',
    summary: 'Menu bar, compact power toolbar, left library tree, tabbed Home workspace with plain lists/tables, dockable panels, and status bar.',
    dimensions: '1280 × 760',
    keyElements: [
      'Native menu bar (File, Edit, View, VM, Tools, Window, Help)',
      '16 px toolbar: Power On, Suspend, Power Off, Snapshot, Full Screen, Send Keys, Settings',
      'Library tree: search, filter, favorites, folders, VM state glyphs + text',
      'Home tab: plain recent VMs table, Create / Open actions, host resource table (no hero banner)',
      'Dockable bottom panel tabs: Snapshots, Performance, Devices, Logs, Network inspector',
      'Bottom status bar: host load, active VM state, guest tools state, cancellable task count',
    ],
  },
  {
    id: 'console',
    title: 'VM Console',
    sectionRef: 'Section 7.4 & 10 · Console',
    summary: 'GPU-presented guest display with visible input-capture release hint, scaling mode selector, special-keys menu, and zero-clutter status bar.',
    dimensions: '1280 × 760',
    keyElements: [
      'Guest framebuffer surface (Fit / Stretch / Integer / 1:1 scaling selector)',
      'Explicit input-capture bar: "Input captured — press Right Ctrl to release"',
      'Special-keys menu (Ctrl+Alt+Del, Ctrl+Alt+F1..F7, PrintScreen)',
      'Multi-monitor switcher, screenshot & recording trigger',
      'Guest tools state indicator (IP, hostname, tools version, clipboard permission)',
    ],
  },
  {
    id: 'vm-settings',
    title: 'VM Settings',
    sectionRef: 'Section 10 · VM Settings',
    summary: 'Left category list, right dense settings form, search filter, inline validation, per-setting reset, restart-required markers, Apply/OK/Cancel.',
    dimensions: '960 × 640',
    keyElements: [
      'Category tree: General, CPU & Topology, Memory, Firmware & vTPM, Storage, Network, Display, USB, Shared Folders, Isolation',
      'Live setting search box filtering left categories and matching fields',
      'Per-setting reset action and explicit restart-required warning marker (icon + text)',
      'Inline validation error explaining what happened, why, and how to fix',
      'Standard desktop dialog footer: Reset page, Cancel, Apply, OK',
    ],
  },
  {
    id: 'network-editor',
    title: 'Virtual Network Editor',
    sectionRef: 'Section 7.3 & 10 · Dialogs',
    summary: 'Visual L2/L3 topology schematic paired with dense subnet table, DHCP/DNS controls, port-forwarding rules, conditioning, and import/export.',
    dimensions: '1040 × 680',
    keyElements: [
      'Split layout: schematic topology canvas on top, editable network table below',
      'Modes: NAT (unprivileged), Bridged (TAP/NDIS), Host-only, LAN segment, VLAN tag',
      'DHCP lease range, DNS proxy & lab override, TCP/UDP port-forward table',
      'Per-adapter conditioning controls (bandwidth, latency, jitter, packet loss) and pcapng capture toggle',
      'Import / Export network profile (.romi-net.toml)',
    ],
  },
  {
    id: 'snapshot-manager',
    title: 'Snapshot Manager',
    sectionRef: 'Section 7.2 & 10 · Dialogs',
    summary: 'Branching snapshot tree with capture thumbnails, disk/RAM delta sizes, timestamp, notes, revert/clone/live-merge actions, and revert-on-power-off flag.',
    dimensions: '1000 × 640',
    keyElements: [
      'DAG / tree view showing base disk, child CoW layers, and "You are here" active pointer',
      'Selected snapshot inspector: 16:10 thumbnail, type (Disk-only vs Full state), delta size, notes',
      'Action bar: Take Snapshot, Revert, Linked Clone, Instant Clone, Live Merge / Delete',
      'Lab safety toggle: Auto-revert to baseline on VM power off',
    ],
  },
  {
    id: 'new-vm-wizard',
    title: 'New VM Wizard',
    sectionRef: 'Section 7.6, 8 & 10 · Wizard',
    summary: 'Two paths: Easy Install (<= 4 user actions, signed OS catalog with SHA-256 verification) and Custom hardware configuration.',
    dimensions: '840 × 580',
    keyElements: [
      'Step indicator (1. Source & Mode -> 2. Guest OS & Profile -> 3. Resources -> 4. Review & Create)',
      'Signed OS catalog manifest list with official ISO URLs and SHA-256 verification status',
      'Unattended setup toggle (cloud-init / preseed / kickstart / Windows answer file) — never bundles ISOs or keys',
      'Strict Isolation lab preset checkbox (disables clipboard, shared folders, agent, network)',
    ],
  },
  {
    id: 'preferences',
    title: 'Preferences',
    sectionRef: 'Section 10 · Preferences',
    summary: 'Host defaults, storage paths, host key binding, theme (System/Light/Dark/High-Contrast), density (Compact/Comfortable), opt-in heart pulse, and strict privacy disclosures.',
    dimensions: '880 × 580',
    keyElements: [
      'Categories: General, Appearance & Density, Input & Hotkeys, Storage & Memory, Updates & Privacy, API & Daemon',
      'Explicit density toggle (Compact 24 px / Comfortable 28 px) and Theme selector',
      'Opt-in heart pulse toggle (off by default per Section 10)',
      'Privacy section: zero telemetry; update checks and crash reports disabled by default and opt-in only',
    ],
  },
  {
    id: 'about',
    title: 'About the Developer',
    sectionRef: 'Section 4 · Exact content',
    summary: 'Strictly about Syed Hamza Ali Shah (no product description or version). Plain layout with no cards or badges; empty about.toml fields hidden completely.',
    dimensions: '520 × 440',
    keyElements: [
      'Small custom vector Romi heart mark (no emoji font)',
      'Plain initials monogram ("SS") or supplied photo — never AI-generated avatar',
      'Name: Syed Hamza Ali Shah · Headline: Software Engineer · Cybersecurity Researcher · and more',
      'Verbatim bio exactly as specified in Section 4',
      'Optional about.toml fields rendered as plain sections only when non-empty',
      'Footer: © 2026 Syed Hamza Ali Shah (Version & Licenses lives separately in Help -> Version and Licenses)',
    ],
  },
];

export const STATUS_ITEMS: StatusItem[] = [
  {
    id: 'M0-01',
    milestone: 'M0',
    area: 'Governance',
    title: 'Charter, STATUS.md, FEATURES.md, SECURITY.md, about.toml',
    status: 'Done (tested)',
    acceptanceTest: 'All root files present; about.toml parser hides empty fields in node:test.',
    notes: 'Committed in workspace root and mirrored in M0 Workbench.',
  },
  {
    id: 'M0-02',
    milestone: 'M0',
    area: 'Architecture',
    title: 'M0 Architecture Decision Records (ADR-0001 through ADR-0006)',
    status: 'Done (tested)',
    acceptanceTest: 'Each ADR states context, decision, alternatives, security impact, and consequences.',
    notes: 'Covers process isolation, Hypervisor trait, .rvd format, IPC protocol, Qt 6 boundary, and third-party policy.',
  },
  {
    id: 'M0-03',
    milestone: 'M0',
    area: 'Security',
    title: 'Threat Model v1 (hostile guest boundary & sandbox matrices)',
    status: 'Done (tested)',
    acceptanceTest: 'Covers Linux (userns/seccomp-bpf/Landlock/cgroups) and Windows (AppContainer/Job/CFG/CET/ACG) + fuzz plan.',
    notes: 'Updated with every future device model per Section 9.',
  },
  {
    id: 'M0-04',
    milestone: 'M0',
    area: 'Brand & Icons',
    title: 'Custom SVG Romi heart mark (16–512 px, 4 variants) & 14 VM icons',
    status: 'Done (tested)',
    acceptanceTest: 'Renders pure SVG across 16–512 px in 4 variants with zero emoji glyphs; downloadable SVG verified.',
    notes: 'Single 1.5 px stroke weight icon family on 16/20/24 px grids.',
  },
  {
    id: 'M0-05',
    milestone: 'M0',
    area: 'Design System',
    title: 'Design tokens (docs/design/tokens.json) & Component Inventory',
    status: 'Done (tested)',
    acceptanceTest: 'Automated WCAG 2.1 contrast tests pass >= 4.5:1 across Light, Dark, and High-Contrast themes.',
    notes: 'Verified via npx tsx --test src/lib/romi.test.ts.',
  },
  {
    id: 'M0-06',
    milestone: 'M0',
    area: 'Wireframes',
    title: '8 annotated SVG wireframes + Section 10 forbidden-list audit',
    status: 'Done (tested)',
    acceptanceTest: 'All 8 wireframes render cleanly with toggleable annotations and approval workflow.',
    notes: 'Held at M0 approval gate: no Qt 6 production screens built until owner approves wireframes.',
  },
  {
    id: 'M0-07',
    milestone: 'M0',
    area: 'Supply Chain',
    title: 'Third-party policy (docs/third-party.md) & CI specification',
    status: 'Done (tested)',
    acceptanceTest: 'Pre-approved exceptions cataloged with license, linking rules, cargo-deny/audit/SBOM gates.',
    notes: 'No GPL/AGPL dependencies permitted without explicit owner sign-off.',
  },
  {
    id: 'M0-08',
    milestone: 'M0',
    area: 'Hypervisor Core',
    title: 'Rust workspace & Hypervisor trait crate (crates/romi-hv)',
    status: 'Blocked',
    acceptanceTest: 'cargo test --workspace passes with #![forbid(unsafe_code)] on safe crates.',
    notes: 'Blocked in this gVisor container: rustc and cargo are not installed.',
  },
  {
    id: 'M0-09',
    milestone: 'M0',
    area: 'Hypervisor Linux',
    title: 'KVM backend running tiny x86-64 guest writing to COM1 (0x3F8)',
    status: 'Blocked',
    acceptanceTest: 'Conformance test boots 16/32/64-bit payload on /dev/kvm and captures exact serial output.',
    notes: 'Blocked in this gVisor container: /dev/kvm hardware virtualization is unavailable.',
  },
  {
    id: 'M0-10',
    milestone: 'M0',
    area: 'Hypervisor Windows',
    title: 'WHP backend running identical serial-port guest on Windows 10/11',
    status: 'Blocked',
    acceptanceTest: 'Same conformance test suite passes on Windows with Hyper-V / VBS / WSL2 enabled.',
    notes: 'Blocked in this container: requires Windows 10 22H2 / 11 x64 host with WHP enabled.',
  },
  {
    id: 'M1-01',
    milestone: 'M1',
    area: 'Virtual Hardware',
    title: 'Memory map, APIC/IOAPIC, HPET/RTC, 16550 UART, PCIe root, Linux direct boot',
    status: 'Planned',
    acceptanceTest: 'romictl run boots unmodified mainline Linux kernel to interactive serial shell on KVM & WHP.',
    notes: 'Depends on M0-08, M0-09, M0-10.',
  },
  {
    id: 'M2-01',
    milestone: 'M2',
    area: 'Desktop & Qt GUI',
    title: 'UEFI (EDK II), framebuffer, xHCI HID, AHCI CD-ROM, NVMe, e1000e + user-mode NAT, first Qt 6 shell',
    status: 'Planned',
    acceptanceTest: 'Linux desktop ISO boots via UEFI with mouse, keyboard, and NAT internet inside Qt 6 shell.',
    notes: 'Qt 6 GUI starts only after M0 wireframe approval.',
  },
  {
    id: 'M3-01',
    milestone: 'M3',
    area: 'Windows & Storage',
    title: 'Secure Boot, vTPM 2.0, Windows 10/11 inbox-driver boot, .rvd v1 + disk snapshots',
    status: 'Planned',
    acceptanceTest: 'Unmodified Windows 11 ISO installs and boots on inbox NVMe/e1000e/xHCI drivers; CoW snapshot < 200 ms.',
    notes: 'Zero third-party drivers required in phase one.',
  },
  {
    id: 'M4-01',
    milestone: 'M4',
    area: 'Guest Tools',
    title: 'Linux & Windows agents, clipboard, resize, time sync, IP report, shared folders, Easy Install',
    status: 'Planned',
    acceptanceTest: 'OS selection to finished desktop in <= 4 user actions with no mid-install prompts.',
    notes: 'Shared-folder mechanism decided by M4 ADR per guest OS.',
  },
  {
    id: 'M5-01',
    milestone: 'M5',
    area: 'Networking & IO',
    title: 'Virtual Network Editor, bridged mode (TAP/NDIS), port-forwarding, pcapng, conditioning, USB, HDA audio',
    status: 'Planned',
    acceptanceTest: 'Host-to-guest bridged traffic, live pcapng capture, latency injection, and USB passthrough pass CI.',
    notes: 'Windows NDIS filter driver requires EV cert + Microsoft attestation signing.',
  },
  {
    id: 'M6-01',
    milestone: 'M6',
    area: 'Snapshots & Protection',
    title: 'Snapshot Manager, linked/instant clones, lazy resume, AES-256-XTS encryption, .romipkg, disk converters',
    status: 'Planned',
    acceptanceTest: '8 GB VM resume < 1 s; instant clone running < 2 s; VMDK/VHDX/VDI/QCOW2 import passes checksum checks.',
    notes: 'All disk format readers implemented from public specifications only.',
  },
  {
    id: 'M7-01',
    milestone: 'M7',
    area: 'Performance',
    title: 'Virtio paravirtual drivers, ballooning, io_uring/IOCP, multi-queue I/O, romi-bench vs Workstation Pro',
    status: 'Planned',
    acceptanceTest: 'Published romi-bench results verify Section 8 targets (or honestly explain any miss).',
    notes: 'Idle Linux guest target: < 2% of 1 host core and < 150 MB extra host RAM.',
  },
  {
    id: 'M8-01',
    milestone: 'M8',
    area: 'Graphics',
    title: 'Multi-monitor, seamless mode, 3D acceleration research track (paravirtual Vulkan first)',
    status: 'Planned',
    acceptanceTest: 'Explicit go/no-go gate report published for Linux paravirtual GPU before Windows driver work.',
    notes: 'Research track with honest reporting.',
  },
  {
    id: 'M9-01',
    milestone: 'M9',
    area: 'Automation & Labs',
    title: 'REST API + OpenAPI + Python client, lab topologies, strict isolation, GDB stub, snapshot fuzz hooks',
    status: 'Planned',
    acceptanceTest: 'Multi-VM lab spins up deterministically via API; GDB attaches and inspects guest physical RAM.',
    notes: 'Loopback-only API with token auth and audit log.',
  },
  {
    id: 'M10-01',
    milestone: 'M10',
    area: 'Release',
    title: 'Fuzzing report, external security review, signed MSI/.deb/.rpm, delta updater, i18n, a11y audit',
    status: 'Planned',
    acceptanceTest: 'Zero critical bugs, signed installers pass verification, 100–300% scaling & screen-reader audit pass.',
    notes: 'Public beta release.',
  },
];

export const STUB_LEDGER: StubEntry[] = [
  {
    marker: 'STUB(romi):hv-kvm-backend',
    location: 'crates/romi-hv/src/kvm.rs (pending native repo)',
    milestone: 'M0',
    blocker: 'No rustc/cargo and no /dev/kvm in gVisor browser container.',
  },
  {
    marker: 'STUB(romi):hv-whp-backend',
    location: 'crates/romi-hv/src/whp.rs (pending native repo)',
    milestone: 'M0',
    blocker: 'No Windows 10/11 host or WinHvPlatform.dll SDK in container.',
  },
  {
    marker: 'STUB(romi):qt6-shell',
    location: 'ui/ (held at M0 wireframe approval gate)',
    milestone: 'M2',
    blocker: 'Wireframes require owner approval first; Qt 6 toolchain not installed in container.',
  },
];

export function filterStatusItems(
  items: StatusItem[],
  opts: { milestone: MilestoneId | 'ALL'; status: FeatureStatus | 'ALL'; query: string }
): StatusItem[] {
  const q = opts.query.trim().toLowerCase();
  return items.filter((item) => {
    if (opts.milestone !== 'ALL' && item.milestone !== opts.milestone) return false;
    if (opts.status !== 'ALL' && item.status !== opts.status) return false;
    if (!q) return true;
    return (
      item.id.toLowerCase().includes(q) ||
      item.title.toLowerCase().includes(q) ||
      item.area.toLowerCase().includes(q) ||
      item.notes.toLowerCase().includes(q)
    );
  });
}

export function countByStatus(items: StatusItem[]): Record<FeatureStatus, number> {
  const counts: Record<FeatureStatus, number> = {
    'Done (tested)': 0,
    'In progress': 0,
    Planned: 0,
    Blocked: 0,
  };
  for (const item of items) {
    counts[item.status]++;
  }
  return counts;
}

export function countApprovedWireframes(approvals: Record<string, WireframeApproval>): {
  approved: number;
  revision: number;
  pending: number;
  total: number;
} {
  let approved = 0;
  let revision = 0;
  for (const wf of WIREFRAME_SPECS) {
    const entry = approvals[wf.id];
    if (entry?.state === 'approved') approved++;
    else if (entry?.state === 'revision') revision++;
  }
  const total = WIREFRAME_SPECS.length;
  return {
    approved,
    revision,
    pending: total - approved - revision,
    total,
  };
}
