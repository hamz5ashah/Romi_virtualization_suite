export type FeatureStatus = 'Done (tested)' | 'Written' | 'In progress' | 'Planned' | 'Blocked';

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
  filename: string;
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
    filename: 'docs/design/wireframes/01-main-window.svg',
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
    filename: 'docs/design/wireframes/02-vm-console.svg',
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
    filename: 'docs/design/wireframes/03-vm-settings.svg',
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
    filename: 'docs/design/wireframes/04-virtual-network-editor.svg',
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
    filename: 'docs/design/wireframes/05-snapshot-manager.svg',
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
    filename: 'docs/design/wireframes/06-new-vm-wizard.svg',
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
    filename: 'docs/design/wireframes/07-preferences.svg',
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
    filename: 'docs/design/wireframes/08-about-developer.svg',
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
    title: 'CHARTER.md (verbatim), STATUS.md, FEATURES.md, SECURITY.md, about.toml',
    status: 'Written',
    acceptanceTest: 'All root files exist on disk; about.toml empty-field parser behavior tested via npm test.',
    notes: 'Documentation is Written; about.toml parser logic is unit-tested.',
  },
  {
    id: 'M0-02',
    milestone: 'M0',
    area: 'Architecture',
    title: 'M0 ADRs (docs/adr/ADR-0001..0008.md incl. Windows lazy restore & KVM/WHP FFI)',
    status: 'Written',
    acceptanceTest: 'All 8 ADR Markdown files exist in docs/adr/ with context, decision, alternatives, security impact, and prototype plan.',
    notes: 'ADR-0007 defines Windows lazy restore Gate Test 1; ADR-0008 evaluates KVM (libc vs rust-vmm) and WHP (windows-sys).',
  },
  {
    id: 'M0-03',
    milestone: 'M0',
    area: 'Security',
    title: 'Threat Model v1 (docs/threat-model/v1.md)',
    status: 'Written',
    acceptanceTest: 'docs/threat-model/v1.md exists with hostile-guest surface table, Linux/Windows sandbox matrices, and fuzz plan.',
    notes: 'Updated with every future device model per Section 9.',
  },
  {
    id: 'M0-04',
    milestone: 'M0',
    area: 'Brand & Icons',
    title: 'Custom SVG Romi heart mark (detailed + <= 32 px small SVGs) & 14 VM icons',
    status: 'Done (tested)',
    acceptanceTest: '8 standalone SVG variants exported to docs/design/brand/, verified valid SVG with zero emoji glyphs.',
    notes: 'Generated from tokens.json brandHeart definitions; zero hardcoded hex in components.',
  },
  {
    id: 'M0-05',
    milestone: 'M0',
    area: 'Design System',
    title: 'Design tokens (docs/design/tokens.json -> generated CSS/TS) & Component Inventory',
    status: 'Done (tested)',
    acceptanceTest: 'npm run generate:tokens builds CSS/TS cleanly; npm test passes >= 4.5:1 text and >= 3.0:1 controlBorder contrast.',
    notes: 'Single source of truth in docs/design/tokens.json; system fonts only; docs/design/component-inventory.md written.',
  },
  {
    id: 'M0-06',
    milestone: 'M0',
    area: 'Wireframes',
    title: '8 standalone annotated SVG wireframes (docs/design/wireframes/01..08.svg)',
    status: 'In progress',
    acceptanceTest: 'All 8 standalone SVGs exported and verified valid XML; awaiting explicit owner approval to close gate.',
    notes: 'Remains In progress until Syed Hamza Ali Shah signs off on all 8 wireframes.',
  },
  {
    id: 'M0-07',
    milestone: 'M0',
    area: 'Supply Chain',
    title: 'Dependency policy, SHA-pinned CI (ubuntu-24.04 & windows-2025), and virt-probe.yml',
    status: 'In progress',
    acceptanceTest: 'CI workflow passes fmt, clippy, test, cargo-deny, cargo-audit, and CycloneDX SBOM on push/PR.',
    notes: 'All GitHub Action SHAs verified via git ls-remote; remains In progress until green CI run.',
  },
  {
    id: 'M0-08',
    milestone: 'M0',
    area: 'Hypervisor Core',
    title: 'Cargo workspace & crates/romi-hv (Hypervisor trait, mock suite, kvm/whp stubs, ADR-0008)',
    status: 'In progress',
    acceptanceTest: 'GitHub Actions ci.yml passes cargo fmt, clippy -D warnings, build, and test on both ubuntu-24.04 & windows-2025.',
    notes: 'Committed with #![forbid(unsafe_code)] outside kvm/whp and zero external crates. Done only when CI is green on both OSes (linked run pending).',
  },
  {
    id: 'M0-09',
    milestone: 'M0',
    area: 'Hypervisor Linux',
    title: 'KVM backend running tiny x86-64 guest writing to COM1 (0x3F8)',
    status: 'Blocked',
    acceptanceTest: 'Conformance test boots payload on /dev/kvm in CI and captures exact serial output.',
    notes: 'Blocked until owner runs virt-probe.yml on ubuntu-24.04 and approves ADR-0008. Test-only mock is not a backend.',
  },
  {
    id: 'M0-10',
    milestone: 'M0',
    area: 'Hypervisor Windows',
    title: 'WHP backend running identical serial-port guest on Windows 10/11',
    status: 'Blocked',
    acceptanceTest: 'Same conformance suite passes on windows-2025 / Windows 10/11 with WHP enabled.',
    notes: 'Blocked until owner runs virt-probe.yml on windows-2025 and approves ADR-0008. Test-only mock is not a backend.',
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
    notes: 'Qt 6 GUI starts only after M0-06 wireframe approval.',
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
    title: 'Snapshot Manager, linked/instant clones, lazy resume (ADR-0007), AES-256-XTS encryption, .romipkg, disk converters',
    status: 'Planned',
    acceptanceTest: '8 GB VM resume < 1 s; instant clone running < 2 s; VMDK/VHDX/VDI/QCOW2 import passes checksum checks.',
    notes: 'Windows lazy restore follows ADR-0007 dual-path prototype plan.',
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
    marker: 'STUB(romi):hv-kvm-open',
    location: 'crates/romi-hv/src/kvm.rs (KvmHypervisor::open)',
    milestone: 'M0',
    blocker: 'Awaiting virt-probe.yml KVM confirmation and ADR-0008 FFI approval.',
  },
  {
    marker: 'STUB(romi):hv-kvm-create-vm',
    location: 'crates/romi-hv/src/kvm.rs (KvmHypervisor::create_vm)',
    milestone: 'M0',
    blocker: 'KVM_CREATE_VM ioctl awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-kvm-map-memory',
    location: 'crates/romi-hv/src/kvm.rs (KvmVm::map_memory)',
    milestone: 'M0',
    blocker: 'KVM_SET_USER_MEMORY_REGION map awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-kvm-unmap-memory',
    location: 'crates/romi-hv/src/kvm.rs (KvmVm::unmap_memory)',
    milestone: 'M0',
    blocker: 'KVM_SET_USER_MEMORY_REGION unmap awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-kvm-create-vcpu',
    location: 'crates/romi-hv/src/kvm.rs (KvmVm::create_vcpu)',
    milestone: 'M0',
    blocker: 'KVM_CREATE_VCPU + mmap(kvm_run) awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-kvm-vcpu-run',
    location: 'crates/romi-hv/src/kvm.rs (KvmVcpu::run)',
    milestone: 'M0',
    blocker: 'KVM_RUN exit decode loop awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-kvm-get-regs',
    location: 'crates/romi-hv/src/kvm.rs (KvmVcpu::get_regs)',
    milestone: 'M0',
    blocker: 'KVM_GET_REGS awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-kvm-set-regs',
    location: 'crates/romi-hv/src/kvm.rs (KvmVcpu::set_regs)',
    milestone: 'M0',
    blocker: 'KVM_SET_REGS awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-kvm-get-sregs',
    location: 'crates/romi-hv/src/kvm.rs (KvmVcpu::get_sregs)',
    milestone: 'M0',
    blocker: 'KVM_GET_SREGS awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-kvm-set-sregs',
    location: 'crates/romi-hv/src/kvm.rs (KvmVcpu::set_sregs)',
    milestone: 'M0',
    blocker: 'KVM_SET_SREGS awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-probe',
    location: 'crates/romi-hv/src/whp.rs (WhpHypervisor::open)',
    milestone: 'M0',
    blocker: 'WHvGetCapability probe awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-create-partition',
    location: 'crates/romi-hv/src/whp.rs (WhpHypervisor::create_vm)',
    milestone: 'M0',
    blocker: 'WHvCreatePartition + WHvSetupPartition awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-map-gpa-range',
    location: 'crates/romi-hv/src/whp.rs (WhpVm::map_memory)',
    milestone: 'M0',
    blocker: 'WHvMapGpaRange awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-unmap-gpa-range',
    location: 'crates/romi-hv/src/whp.rs (WhpVm::unmap_memory)',
    milestone: 'M0',
    blocker: 'WHvUnmapGpaRange awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-create-vp',
    location: 'crates/romi-hv/src/whp.rs (WhpVm::create_vcpu)',
    milestone: 'M0',
    blocker: 'WHvCreateVirtualProcessor awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-run-vp',
    location: 'crates/romi-hv/src/whp.rs (WhpVcpu::run)',
    milestone: 'M0',
    blocker: 'WHvRunVirtualProcessor awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-get-regs',
    location: 'crates/romi-hv/src/whp.rs (WhpVcpu::get_regs)',
    milestone: 'M0',
    blocker: 'WHvGetVirtualProcessorRegisters (GP) awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-set-regs',
    location: 'crates/romi-hv/src/whp.rs (WhpVcpu::set_regs)',
    milestone: 'M0',
    blocker: 'WHvSetVirtualProcessorRegisters (GP) awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-get-sregs',
    location: 'crates/romi-hv/src/whp.rs (WhpVcpu::get_sregs)',
    milestone: 'M0',
    blocker: 'WHvGetVirtualProcessorRegisters (sregs) awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):hv-whp-set-sregs',
    location: 'crates/romi-hv/src/whp.rs (WhpVcpu::set_sregs)',
    milestone: 'M0',
    blocker: 'WHvSetVirtualProcessorRegisters (sregs) awaiting virt-probe.yml & ADR-0008.',
  },
  {
    marker: 'STUB(romi):qt6-shell',
    location: 'ui/README.md (held at M0-06 wireframe approval gate)',
    milestone: 'M2',
    blocker: 'Wireframes require explicit owner approval; Qt 6 toolchain built via native CI.',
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
    Written: 0,
    'In progress': 0,
    Planned: 0,
    Blocked: 0,
  };
  for (const item of items) {
    counts[item.status]++;
  }
  return counts;
}

export function countApprovedWireframes(
  approvals: Record<string, WireframeApproval>,
  specs: ReadonlyArray<Pick<WireframeSpec, 'id'>> = WIREFRAME_SPECS
): {
  approved: number;
  revision: number;
  pending: number;
  total: number;
} {
  let approved = 0;
  let revision = 0;
  for (const wf of specs) {
    const entry = approvals[wf.id];
    if (entry?.state === 'approved') approved++;
    else if (entry?.state === 'revision') revision++;
  }
  const total = specs.length;
  return {
    approved,
    revision,
    pending: total - approved - revision,
    total,
  };
}
