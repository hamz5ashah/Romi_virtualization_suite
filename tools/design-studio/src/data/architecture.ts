export interface AdrEntry {
  id: string;
  file: string;
  title: string;
  status: 'Accepted (M0)' | 'Proposed (M0)';
  area: string;
  context: string;
  decision: string;
  alternatives: string[];
  securityImpact: string;
  consequences: string[];
}

export interface ThreatSurfaceRow {
  surface: string;
  vector: string;
  impact: string;
  mitigation: string;
  fuzzTarget: string;
  milestone: string;
}

export interface HardestProblem {
  rank: number;
  title: string;
  whyHard: string;
  deriskPlan: string;
  exitGate: string;
}

export interface EnvironmentOption {
  id: string;
  label: string;
  recommended?: boolean;
  pros: string[];
  cons: string[];
}

export const M0_ADRS: AdrEntry[] = [
  {
    id: 'ADR-0001',
    file: 'docs/adr/ADR-0001-process-isolation.md',
    title: 'Multi-process isolation boundary (romid, romi-vmm, romi, romictl, romi-helper)',
    status: 'Accepted (M0)',
    area: 'Process Architecture',
    context:
      'A single-process hypervisor+GUI exposes the user session, all other VMs, and host credentials if any virtual device model has a memory safety or logic bug. Closing or crashing the GUI also must never terminate running VMs.',
    decision:
      'Split Romi into five distinct binaries: unprivileged per-user daemon (romid), one OS-sandboxed VMM per VM (romi-vmm), separate Qt 6 GUI (romi), full-parity CLI (romictl), and a narrow privileged helper (romi-helper) strictly for bridged networking, USB binding, and installer tasks.',
    alternatives: [
      'Monolithic GUI + VMM process (rejected: crash stops VMs, huge attack surface).',
      'Root-owned central daemon running all VMs (rejected: compromises host on single guest escape).',
    ],
    securityImpact:
      'Contains guest-triggered device bugs inside a low-privilege, seccomp/Landlock (Linux) or AppContainer/Job (Windows) sandbox per VM.',
    consequences: [
      'Requires a versioned local IPC protocol (Unix domain socket / Windows named pipe) between romi, romictl, romid, and romi-vmm.',
      'Requires shared-memory ring buffers (memfd / file mapping) for zero-copy framebuffer presentation.',
    ],
  },
  {
    id: 'ADR-0002',
    file: 'docs/adr/ADR-0002-hypervisor-trait-kvm-whp.md',
    title: 'Unified Hypervisor trait over KVM (Linux) and WHP (Windows)',
    status: 'Accepted (M0)',
    area: 'Hypervisor Layer',
    context:
      'On Windows 10 22H2 and Windows 11, users run Hyper-V, Core Isolation (VBS/HVCI), and WSL2. Private VT-x/AMD-V kernel drivers conflict with VBS, require EV + Microsoft attestation signing, and expand the ring-0 attack surface.',
    decision:
      'Define a single Rust Hypervisor trait in crates/romi-hv with two first-class backends: KVM (/dev/kvm on Linux) and Windows Hypervisor Platform (WinHvPlatform.dll on Windows). Both backends execute the exact same conformance test suite starting in M0.',
    alternatives: [
      'Custom ring-0 VT-x/AMD-V kernel driver from day one (rejected for M0–M8 due to VBS conflict and signing blockers; deferred to optional post-M8 research track).',
      'Wrapping QEMU or VirtualBox internals (rejected: violates original-work rule and weakens security isolation).',
    ],
    securityImpact:
      'Eliminates custom host kernel code for CPU virtualization; keeps unsafe FFI strictly inside crates/romi-hv with documented invariants.',
    consequences: [
      'Must normalize interrupt injection, MSR filtering, and CPUID quirks between KVM and WHP.',
      'Nested virtualization and some performance counters depend on host OS WHP/KVM feature parity.',
    ],
  },
  {
    id: 'ADR-0003',
    file: 'docs/adr/ADR-0003-rvd-disk-format-v1.md',
    title: 'Native .rvd sparse Copy-on-Write disk format v1 specification',
    status: 'Accepted (M0)',
    area: 'Storage Engine',
    context:
      'To beat Workstation Pro by >= 10x on snapshots, reverts, and clones while maintaining crash safety, Romi needs a verifiable native storage format supporting CoW chains, per-cluster checksums, zstd compression, TRIM/UNMAP, changed-block tracking, and AES-256-XTS encryption.',
    decision:
      'Design .rvd v1 with immutable 4 KiB superblock header + dual A/B atomic metadata roots (BLAKE3-verified), 64 KiB default clusters, two-level L1/L2 allocation tables, optional zstd per-cluster compression, per-cluster BLAKE3 checksums, and Argon2id-wrapped AES-256-XTS keys.',
    alternatives: [
      'Adopting QCOW2 as native format (rejected: harder to guarantee atomic CoW CBT + lazy memory integration and clean Rust fuzzing).',
      'Raw sparse host files only (rejected: breaks portable cross-OS snapshots, compression, and checksums between NTFS and ext4/btrfs/XFS).',
    ],
    securityImpact:
      'Every metadata table read validates bounds, acyclic parent links, and BLAKE3 digests before allocation; fuzzed continuously in crates/romi-fuzz.',
    consequences: [
      'Disk-only snapshots are O(1) metadata forks (< 200 ms target).',
      'VMDK, VHD/VHDX, VDI, and QCOW2 remain clean import/export converters written from public specs in M6.',
    ],
  },
  {
    id: 'ADR-0004',
    file: 'docs/adr/ADR-0004-ipc-and-framebuffer-transport.md',
    title: 'Versioned local IPC protocol & framebuffer transport (romid <-> romi/romictl)',
    status: 'Accepted (M0)',
    area: 'Control Plane',
    context:
      'Both Qt 6 (C++17) and romictl (Rust) must control romid with identical semantics and zero main-thread blocking (> 16 ms), while guest display frames (up to 4K/8K) must add under one frame of latency.',
    decision:
      'Use a length-prefixed, explicitly versioned binary framing protocol over Unix domain sockets (Linux, mode 0600) and DACL-restricted named pipes (Windows) for control + event streams. Pass display surfaces via OS shared memory handles (memfd/DMA-BUF or DXGI shared handles) with dirty-rect notifications.',
    alternatives: [
      'HTTP/JSON over loopback for GUI framebuffer streaming (rejected: serialization copy overhead breaks < 1 frame latency budget).',
      'Embedding Qt directly inside Rust VMM (rejected: breaks crash isolation and ADR-0001).',
    ],
    securityImpact:
      'Peer credentials (SO_PEERCRED / GetNamedPipeClientProcessId) verified on every connection; loopback REST API (romi-api) requires per-session bearer token with rate limiting and zero wildcard CORS.',
    consequences: [
      'C++17 client bindings in ui/ are verified from the same schema test vectors as Rust.',
    ],
  },
  {
    id: 'ADR-0005',
    file: 'docs/adr/ADR-0005-qt6-ui-boundary-and-wireframe-gate.md',
    title: 'Qt 6 Widgets (C++17) native desktop UI boundary & wireframe gate',
    status: 'Accepted (M0)',
    area: 'Desktop UI',
    context:
      'Romi targets dense, calm, keyboard-first desktop workflows (cold start < 1.5 s, zero main-thread stalls > 16 ms, native menus/fonts/accessibility on Windows and Linux) without web-view shell bloat.',
    decision:
      'Implement the production desktop shell in Qt 6 Widgets (LGPLv3 dynamically linked) with custom-painted components for snapshot trees, performance graphs, and GPU-accelerated console presentation (Direct3D on Windows, Vulkan/OpenGL on Linux). Enforce a mandatory M0 wireframe approval gate before building any Qt screens.',
    alternatives: [
      'Electron / Tauri web-view shell (explicitly forbidden by Charter Section 5 and Section 10).',
      'Separate WinUI 3 + GTK 4 codebases (rejected: doubles UI maintenance and risks behavior drift).',
    ],
    securityImpact:
      'UI process never maps guest RAM directly; only read-only framebuffer shared surfaces cross from romi-vmm to romi.',
    consequences: [
      'docs/design/tokens.json feeds both tools/design-studio/ and Qt 6 theme generation.',
    ],
  },
  {
    id: 'ADR-0006',
    file: 'docs/adr/ADR-0006-third-party-dependencies-and-sbom.md',
    title: 'Third-party dependency allow-list, vendoring, and SBOM enforcement',
    status: 'Accepted (M0)',
    area: 'Supply Chain',
    context:
      'A virtualization product handles untrusted guest inputs and high-value developer environments; transitive dependency sprawl creates supply-chain and license risk.',
    decision:
      'Restrict third-party code strictly to Section 6 pre-approved exceptions (Qt 6 LGPL dynamic, EDK II OVMF from source, TPM 2.0 reference, vetted AES-XTS/Argon2id/BLAKE3/zstd crates, short audited Rust std/crate allow-list, OS APIs). Enforce cargo-deny (tools/deny.toml), cargo-audit, pinned lockfiles, vendoring, and CycloneDX SBOM generation in .github/workflows/ci.yml.',
    alternatives: [
      'Unrestricted crates.io dependency graph (rejected: unacceptable audit and license risk).',
    ],
    securityImpact:
      'Prevents accidental GPL/AGPL contamination, catches known CVEs in CI, and guarantees reproducible offline builds.',
    consequences: [
      'Every new crate outside the allow-list requires an ADR with license and security sign-off.',
    ],
  },
  {
    id: 'ADR-0007',
    file: 'docs/adr/ADR-0007-windows-lazy-memory-restore.md',
    title: 'Lazy memory restore on Windows (file-backed sections vs. on-demand GPA mapping)',
    status: 'Proposed (M0)',
    area: 'Windows Memory / M6',
    context:
      'Windows WHP has no Linux userfaultfd equivalent, yet Section 8 requires resuming an 8 GiB VM in < 1 s and instant clones in < 2 s without custom ring-0 drivers under Hyper-V/VBS.',
    decision:
      'Adopt a Dual-Path Hybrid behind LazyMemoryBackend: (1) File-backed Win32 sections (CreateFileMapping + FILE_MAP_COPY -> WHvMapGpaRange) for unencrypted local snapshots and OS-level CoW instant clones; (2) 64 KiB chunked on-demand GPA mapping via WHvRunVpExitReasonMemoryAccess + hot working-set pre-map + background hydration for AES-256-XTS/zstd encrypted snapshots.',
    alternatives: [
      'File-backed sections only (cannot decrypt/decompress .rvd clusters in flight without writing plaintext RAM to disk).',
      'On-demand WHP VMEXIT mapping only (loses zero-VMEXIT kernel CoW page sharing for instant clones).',
    ],
    securityImpact:
      'Option 1 brokers read-only handles from romid to AppContainer romi-vmm; Option 2 decrypts and verifies BLAKE3 tags in memory with zero plaintext disk writes.',
    consequences: [
      '5-step native Windows 11 + WHP prototype plan in crates/romi-bench: Test 1 first checks whether WHvMapGpaRange pins or commits file-backed pages at map time (pass/disqualify gate for Option 1), followed by FILE_MAP_COPY CoW sharing, WHvMapGpaRange churn microbench, 32 MiB hot-set pre-map + hydration, and the < 1 s / < 2 s Section 8 gate.',
    ],
  },
  {
    id: 'ADR-0008',
    file: 'docs/adr/ADR-0008-kvm-whp-ffi-strategy.md',
    title: 'KVM (raw ioctls via libc vs rust-vmm) & WHP (windows-sys) FFI strategy',
    status: 'Proposed (M0)',
    area: 'Hypervisor FFI / M0-08',
    context:
      'crates/romi-hv requires OS bindings to /dev/kvm on Linux and WinHvPlatform.dll on Windows while adhering strictly to docs/third-party.md and isolating unsafe blocks strictly inside kvm.rs and whp.rs.',
    decision:
      'Propose raw KVM ioctls via minimal libc (rejecting broader rust-vmm crates for M0-M1) and Microsoft-maintained windows-sys (Win32_Foundation + Win32_System_Hypervisor only). Neither crate is added to Cargo.toml until Syed Hamza Ali Shah approves ADR-0008 after virt-probe.yml results.',
    alternatives: [
      'rust-vmm crates (kvm-ioctls / kvm-bindings): pulls larger transitive dependency graph for simple M0 ioctls.',
      'Zero-crate hand-written C extern declarations: avoids all crates but risks ABI/struct drift across musl/Windows headers.',
    ],
    securityImpact:
      'Keeps #![forbid(unsafe_code)] on all non-backend modules; requires explicit // SAFETY comments inside kvm.rs and whp.rs.',
    consequences: [
      'M0-08 ships crates/romi-hv with zero external crates, full conformance suite + #[cfg(test)] mock, and STUB(romi) markers until ADR-0008 is approved.',
    ],
  },
];

export const THREAT_SURFACES: ThreatSurfaceRow[] = [
  {
    surface: 'PIO / MMIO device registers',
    vector: 'Malicious guest writes malformed descriptors, OOB offsets, or rapid register thrashing (16550, PCIe, NVMe, AHCI, xHCI, e1000e).',
    impact: 'Host VMM crash, integer overflow, memory corruption, or host CPU DoS.',
    mitigation: 'Safe Rust (#![forbid(unsafe_code)]) in romi-devices, checked arithmetic, bounded queues, per-VM sandbox + CPU quota.',
    fuzzTarget: 'fuzz_nvme_cmd, fuzz_xhci_trb, fuzz_e1000e_desc, fuzz_ahci_fis',
    milestone: 'M1–M3',
  },
  {
    surface: 'Guest DMA & memory map',
    vector: 'Guest points DMA scatter-gather lists at unmapped GPA, MMIO holes, or overlapping rings (TOCTOU double-fetch).',
    impact: 'Out-of-bounds host memory read/write or guest-controlled host memory exhaustion.',
    mitigation: 'Copy descriptor into VMM-owned Rust struct once before validation; bounds-checked GuestMemory accessors only.',
    fuzzTarget: 'fuzz_guest_mem_dma, fuzz_virtio_ring',
    milestone: 'M1–M7',
  },
  {
    surface: 'Disk image parser (.rvd / VMDK / QCOW2 / VHDX / VDI)',
    vector: 'Crafted backing-file paths (path traversal), cyclic snapshot chains, zip-bomb zstd clusters, or corrupted L1/L2 tables.',
    impact: 'Arbitrary host file read, infinite recursion, OOM, or silent corruption.',
    mitigation: 'Strict canonical path allow-list under VM directory, max chain depth (64), hard decompressed cluster cap, BLAKE3 checksums.',
    fuzzTarget: 'fuzz_rvd_header, fuzz_qcow2_open, fuzz_vmdk_desc, fuzz_vhdx_bat',
    milestone: 'M3–M6',
  },
  {
    surface: 'User-mode TCP/IP & virtual switch',
    vector: 'Malformed Ethernet/IPv4/IPv6/ARP/DHCP/DNS/TCP frames, fragmentation floods, or SSRF to host loopback.',
    impact: 'VMM memory exhaustion, host loopback service access, or cross-VM packet leakage.',
    mitigation: 'Strict packet parser in safe Rust, explicit loopback/RFC1918 egress blocklists, bounded flow table, per-adapter rate limits.',
    fuzzTarget: 'fuzz_net_frame, fuzz_dhcp_pkt, fuzz_dns_proxy',
    milestone: 'M2–M5',
  },
  {
    surface: 'Guest agent channel, clipboard & shared folders',
    vector: 'Compromised guest sends oversized clipboard blobs, symlink escapes in shared folders, or forged RPC frames.',
    impact: 'Host filesystem traversal, clipboard poisoning, or UI freeze.',
    mitigation: 'Versioned authenticated channel, opt-in per-VM permission flags, openat2/RESOLVE_BENEATH (Linux) & canonical handle checks (Windows), strict isolation profile disables all channels.',
    fuzzTarget: 'fuzz_agent_rpc, fuzz_shared_path',
    milestone: 'M4',
  },
  {
    surface: 'Privileged helper (romi-helper) & local API (romi-api)',
    vector: 'Local unprivileged process attempts command injection via bridged interface names or unauthenticated API calls.',
    impact: 'Host privilege escalation or unauthorized VM control.',
    mitigation: 'Minimal static allow-listed IPC operations in romi-helper (no shell exec); loopback-only romi-api with high-entropy token, rate limiting, and audit log.',
    fuzzTarget: 'fuzz_helper_ipc, fuzz_api_json',
    milestone: 'M5–M9',
  },
];

export const SANDBOX_MATRIX = [
  {
    control: 'Process privilege',
    linux: 'Unprivileged UID inside user namespace (CLONE_NEWUSER); zero capabilities.',
    windows: 'AppContainer SID or Low Integrity restricted token; all privileges stripped.',
  },
  {
    control: 'Syscall / API filter',
    linux: 'Strict seccomp-bpf allow-list applied immediately after KVM/memfd initialization.',
    windows: 'Win32k system call disable + CFG + CET shadow stacks + ACG where WHP permits.',
  },
  {
    control: 'Filesystem access',
    linux: 'Landlock LSM + pre-opened FDs passed from romid (no open() on host paths).',
    windows: 'Pre-opened file handles inherited from romid; AppContainer blocks arbitrary FS access.',
  },
  {
    control: 'Resource containment',
    linux: 'cgroups v2 CPU weight/max, memory.max, pids.max per VM instance.',
    windows: 'Windows Job Object CPU rate control, memory commit cap, active process limit = 1.',
  },
  {
    control: 'Secrets hygiene',
    linux: 'mlock() + zeroize-on-drop; keys stored in libsecret (never in .romi.toml or logs).',
    windows: 'VirtualLock() + zeroize-on-drop; keys wrapped via DPAPI / Windows Credential Manager.',
  },
];

export const HARDEST_PROBLEMS: HardestProblem[] = [
  {
    rank: 1,
    title: 'KVM vs. Windows Hypervisor Platform (WHP) behavioral parity under VBS/Hyper-V',
    whyHard:
      'KVM provides in-kernel LAPIC/IOAPIC/PIT/irqchip options, whereas WHP exposes a lower-level partition/vCPU execution API with subtle differences in APIC virtualization, MSR interception, CPUID leaves, and MMIO exit decoding—especially when booting modern Windows 11 with Secure Boot and vTPM.',
    deriskPlan:
      'Build a single shared conformance test suite in M0 (tiny real/protected/long-mode payloads testing PIO, MMIO, APIC timer, SMP, and CPUID) that runs identically on Linux KVM and Windows WHP in CI on virtualization-enabled runners from day one.',
    exitGate: 'Both backends pass 100% of the M0 serial-port and M1 interrupt conformance suite with zero skipped assertions.',
  },
  {
    rank: 2,
    title: 'Sub-second 8 GB resume & instant clones (>= 10x faster than Workstation Pro)',
    whyHard:
      'Traditional hypervisors linearly read multi-gigabyte memory images from disk before resuming vCPUs. Achieving < 1 s resume and < 2 s instant clones requires userfaultfd on Linux and the ADR-0007 dual-path FILE_MAP_COPY / on-demand WHP fault pipeline on Windows synchronized with .rvd CoW snapshots.',
    deriskPlan:
      'Execute the ADR-0007 4-phase Windows WHP prototype plan alongside the M3 .rvd CoW engine and benchmark against unmodified Workstation Pro using reproducible romi-bench workloads.',
    exitGate: 'Measured < 200 ms disk snapshot, < 1 s 8 GB resume to responsive guest, and < 2 s instant clone in romi-bench.',
  },
  {
    rank: 3,
    title: 'Windows kernel driver signing & cross-OS bridged networking / display drivers',
    whyHard:
      'Windows 11 with Secure Boot and HVCI enforces Microsoft attestation signing (requiring an EV code-signing certificate and Partner Center account) for NDIS filter drivers (bridged Wi-Fi/Ethernet), IddCx display drivers, and paravirtual storage/network drivers. Unsigned drivers cannot load outside test-signing mode.',
    deriskPlan:
      'Design Phase 1 (M1–M3) strictly around inbox Windows/Linux drivers (NVMe, AHCI, e1000e, xHCI, UEFI GOP) and unprivileged user-mode NAT so Romi boots and networks with zero custom drivers. Gate NDIS/IddCx/virtio Windows drivers behind test-signing CI in M4–M5 and schedule EV + attestation signing explicitly in M10.',
    exitGate: 'Full inbox-driver Windows 11 boot in M3 with zero unsigned host/guest drivers required.',
  },
];

export const REPO_LAYOUT = `romi/
├── Cargo.toml                 # Rust workspace manifest (M0-08 In progress)
├── rust-toolchain.toml        # Pinned stable Rust toolchain (1.100.1, rustfmt, clippy)
├── CHARTER.md                 # Verbatim project charter (Written)
├── STATUS.md                  # Honest status ledger & STUB(romi) list (Written)
├── FEATURES.md                # Milestone feature matrix M0–M10 (Written)
├── SECURITY.md                # Threat posture & coordinated disclosure (Written)
├── about.toml                 # Empty optional developer metadata (Written)
├── .github/workflows/
│   ├── ci.yml                 # Design studio, ubuntu-24.04/windows-2025 Rust CI, deny, audit, SBOM
│   ├── format.yml             # Manual workflow_dispatch rustfmt auto-commit (actions/checkout only)
│   └── virt-probe.yml         # Manual workflow_dispatch KVM / WHP probe (zero third-party actions)
├── crates/
│   └── romi-hv/               # Unified Hypervisor trait + test-only mock + kvm/whp stubs
├── ui/                        # Qt 6 Widgets C++17 shell (Held at M0-06 wireframe gate)
├── guest/                     # Windows drivers/agent & Linux packages (Planned M4/M7)
├── docs/
│   ├── adr/                   # ADR-0001 through ADR-0008 (Written / Proposed)
│   ├── threat-model/v1.md     # Threat Model v1 (Written)
│   ├── design/
│   │   ├── tokens.json        # Single source of truth for CSS/TS tokens (Done/tested)
│   │   ├── component-inventory.md
│   │   ├── brand/             # 8 standalone Romi heart SVGs (detailed + small)
│   │   └── wireframes/        # 8 standalone annotated SVG wireframes (In progress: gate)
│   └── third-party.md         # Pre-approved exceptions & SBOM policy (Written)
└── tools/
    ├── deny.toml              # cargo-deny license & advisory policy (Written)
    └── design-studio/         # M0 review workbench + token/SVG generators`;

export const ENVIRONMENT_OPTIONS: EnvironmentOption[] = [
  {
    id: 'opt-local-hybrid',
    label: 'Option A — Use tools/design-studio/ for M0 sign-off, then start M0-08 natively on Linux/Windows',
    recommended: true,
    pros: [
      'Honors every non-negotiable rule: zero fake progress, real wireframe approval gate, real WCAG-tested tokens.',
      'Exports standalone SVGs, real ADR files (0001–0007), real Threat Model v1, and CI/deny.toml configs.',
      'Cleanly hands off M0-08/09/10 (Rust + KVM + WHP) to a native workstation with hardware virtualization.',
    ],
    cons: [
      'Cannot compile or run Rust, /dev/kvm, WHP, or Qt 6 inside this gVisor browser container.',
    ],
  },
  {
    id: 'opt-rust-scaffold',
    label: 'Option B — Write uncompiled Rust/C++ source files into this sandbox without compiling or testing them',
    pros: [
      'Produces unverified .rs/.cpp files immediately.',
    ],
    cons: [
      'Violates Rule 2 ("Never report a feature you did not test") and Rule 6 ("Build, test, and run after each change").',
    ],
  },
  {
    id: 'opt-web-emulation',
    label: 'Option C — Replace the native hypervisor with a browser JS/Wasm emulator',
    pros: [
      'Would execute inside a web browser.',
    ],
    cons: [
      'Violates Section 1, Section 5 (Rust + KVM/WHP + Qt 6, no web-view shell), and Section 8 performance targets.',
    ],
  },
];

export const FORBIDDEN_LIST_AUDIT = [
  { rule: 'No purple-to-blue/pink gradients, glassmorphism, blur, neon glows, or glossy highlights', status: 'Verified clean' },
  { rule: 'No oversized rounded cards, pill-shaped everything, shadows on every surface, or centered hero sections', status: 'Verified clean' },
  { rule: 'No emoji or clip-art as icons; single consistent 1.5 px stroke SVG family + custom vector heart mark', status: 'Verified clean' },
  { rule: 'No KPI tiles with big numbers and no purpose, no fake charts, no lorem ipsum', status: 'Verified clean' },
  { rule: 'No bouncy/long animations or shimmer placeholders; motion strictly 80–150 ms ease-out', status: 'Verified clean' },
  { rule: 'No marketing words ("Seamless", "Supercharge", "Unleash", "Magic"), exclamation marks, or sparkles', status: 'Verified clean' },
  { rule: 'No external font requests (zero third-party font CDNs); system UI + monospace stacks only', status: 'Verified clean' },
];
