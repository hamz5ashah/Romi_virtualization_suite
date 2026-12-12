import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import { auditThemeContrast, getContrastRatio, meetsWcagAA, type ThemeMode } from './tokens';
import {
  DEVELOPER_FIXED,
  EMPTY_ABOUT_TOML,
  getInitialsMonogram,
  getVisibleOptionalSections,
  parseAboutToml,
} from './about';
import {
  countApprovedWireframes,
  countByStatus,
  filterStatusItems,
  type StatusItem,
} from './status';

const repoRoot = path.resolve(import.meta.dirname, '../../../..');

test('all Light, Dark, and High-Contrast tokens pass WCAG AA text (>= 4.5:1) and controlBorder (>= 3.0:1)', () => {
  const themes: ThemeMode[] = ['light', 'dark', 'high-contrast'];
  for (const mode of themes) {
    const rows = auditThemeContrast(mode);
    const controlBorderChecks = rows.filter((r) => r.pair.startsWith('Control border'));
    assert.ok(controlBorderChecks.length >= 2, `Expected controlBorder checks on surface & canvas for ${mode}`);
    for (const row of rows) {
      assert.equal(
        row.passes,
        true,
        `${mode} failed ${row.standard} on "${row.pair}": ${row.fg} on ${row.bg} = ${row.ratio}:1 (need >= ${row.required}:1)`
      );
    }
  }
});

test('contrast helper computes known black/white ratio accurately', () => {
  assert.equal(getContrastRatio('#000000', '#FFFFFF'), 21);
  assert.equal(meetsWcagAA('#16171A', '#FFFFFF'), true);
  assert.equal(meetsWcagAA('#999999', '#FFFFFF'), false);
});

test('Section 4 About parser hides all empty about.toml fields completely', () => {
  const parsed = parseAboutToml(EMPTY_ABOUT_TOML);
  assert.equal(parsed.photo, '');
  assert.equal(parsed.extra_bio, '');
  assert.deepEqual(parsed.education, []);
  assert.deepEqual(parsed.experience, []);
  assert.deepEqual(parsed.research_interests, []);
  assert.deepEqual(parsed.notable_work, []);
  assert.deepEqual(parsed.certifications, []);
  assert.deepEqual(getVisibleOptionalSections(parsed), []);
});

test('Section 4 About parser loads populated fields cleanly and derives monogram', () => {
  const sample = `
photo = ""
extra_bio = "Focuses on low-level hypervisor isolation."
research_interests = ["Virtualization security", "Fuzzing"]
[links]
github = "https://github.com/example"
email = ""
`;
  const parsed = parseAboutToml(sample);
  assert.equal(parsed.extra_bio, 'Focuses on low-level hypervisor isolation.');
  assert.deepEqual(parsed.research_interests, ['Virtualization security', 'Fuzzing']);
  assert.equal(parsed.links.github, 'https://github.com/example');
  assert.equal(parsed.links.email, '');
  assert.deepEqual(getVisibleOptionalSections(parsed), [
    'extra_bio',
    'research_interests',
    'links',
  ]);
  assert.equal(getInitialsMonogram(DEVELOPER_FIXED.name), 'SS');
  assert.equal(
    DEVELOPER_FIXED.bio,
    'Syed Hamza Ali Shah is a software engineer and cybersecurity researcher, working across software development, security research, and more.'
  );
});

test('filterStatusItems filters by milestone, status, and case-insensitive query behaviorally', () => {
  const fixtures: StatusItem[] = [
    {
      id: 'T-01',
      milestone: 'M0',
      area: 'Hypervisor',
      title: 'KVM serial guest conformance',
      status: 'Blocked',
      acceptanceTest: 'Runs on /dev/kvm',
      notes: 'Requires Linux hardware virtualization',
    },
    {
      id: 'T-02',
      milestone: 'M0',
      area: 'Design',
      title: 'Standalone SVG wireframes',
      status: 'In progress',
      acceptanceTest: 'Owner approval',
      notes: 'Awaiting sign-off',
    },
    {
      id: 'T-03',
      milestone: 'M1',
      area: 'Storage',
      title: 'NVMe controller stub',
      status: 'Planned',
      acceptanceTest: 'Boots Linux rootfs',
      notes: 'Inbox driver target',
    },
    {
      id: 'T-04',
      milestone: 'M0',
      area: 'Docs',
      title: 'Threat model document',
      status: 'Written',
      acceptanceTest: 'File exists',
      notes: 'Security boundary table',
    },
  ];

  // Milestone filter only
  const m0Only = filterStatusItems(fixtures, { milestone: 'M0', status: 'ALL', query: '' });
  assert.deepEqual(m0Only.map((i) => i.id), ['T-01', 'T-02', 'T-04']);

  // Combined milestone + status filter
  const m0Blocked = filterStatusItems(fixtures, { milestone: 'M0', status: 'Blocked', query: '' });
  assert.deepEqual(m0Blocked.map((i) => i.id), ['T-01']);

  // Case-insensitive query across title and notes
  const byQuery = filterStatusItems(fixtures, { milestone: 'ALL', status: 'ALL', query: 'INBOX' });
  assert.deepEqual(byQuery.map((i) => i.id), ['T-03']);

  // Zero matches
  const none = filterStatusItems(fixtures, { milestone: 'M1', status: 'Blocked', query: '' });
  assert.equal(none.length, 0);

  // Tally behavior
  const tally = countByStatus(fixtures);
  assert.equal(tally.Blocked, 1);
  assert.equal(tally['In progress'], 1);
  assert.equal(tally.Planned, 1);
  assert.equal(tally.Written, 1);
  assert.equal(tally['Done (tested)'], 0);
});

test('countApprovedWireframes tracks pending, approved, and revision states behaviorally', () => {
  const sampleSpecs = [{ id: 'a' }, { id: 'b' }, { id: 'c' }, { id: 'd' }];

  assert.deepEqual(countApprovedWireframes({}, sampleSpecs), {
    approved: 0,
    revision: 0,
    pending: 4,
    total: 4,
  });

  // Unknown IDs in approvals map are ignored
  assert.deepEqual(
    countApprovedWireframes(
      {
        a: { state: 'approved', note: '' },
        b: { state: 'revision', note: 'Adjust spacing' },
        unknown: { state: 'approved', note: 'stale' },
      },
      sampleSpecs
    ),
    {
      approved: 1,
      revision: 1,
      pending: 2,
      total: 4,
    }
  );
});

test('repository artifacts exist on disk: ADRs 0001-0008, threat model, CI, virt-probe, deny.toml, romi-hv crate, and 8 standalone SVG wireframes', () => {
  const requiredFiles = [
    'CHARTER.md',
    'STATUS.md',
    'FEATURES.md',
    'SECURITY.md',
    'about.toml',
    'Cargo.toml',
    'rust-toolchain.toml',
    'crates/romi-devices/Cargo.toml',
    'crates/romi-devices/src/lib.rs',
    'crates/romi-devices/src/pio.rs',
    'crates/romi-devices/src/mmio.rs',
    'crates/romi-devices/src/cmos.rs',
    'crates/romi-devices/src/ioapic.rs',
    'crates/romi-devices/src/kbd8042.rs',
    'crates/romi-devices/src/pic.rs',
    'crates/romi-devices/src/pit.rs',
    'crates/romi-devices/src/sysctrl.rs',
    'crates/romi-devices/src/uart.rs',
    'crates/romi-hv/Cargo.toml',
    'crates/romi-hv/src/lib.rs',
    'crates/romi-hv/src/error.rs',
    'crates/romi-hv/src/linux_boot.rs',
    'crates/romi-hv/src/memory.rs',
    'crates/romi-hv/src/mmio_decode.rs',
    'crates/romi-hv/src/pit_timer.rs',
    'crates/romi-hv/src/regs.rs',
    'crates/romi-hv/src/traits.rs',
    'crates/romi-hv/src/conformance.rs',
    'crates/romi-hv/src/mock.rs',
    'crates/romi-hv/src/kvm.rs',
    'crates/romi-hv/src/whp.rs',
    'crates/romi-hv/tests/kvm_guest.rs',
    'crates/romi-hv/tests/whp_guest.rs',
    'crates/romi-hv/tests/long_mode_guest.rs',
    'crates/romi-hv/tests/uart_guest.rs',
    'crates/romi-hv/tests/mmio_guest.rs',
    'crates/romi-hv/tests/interrupt_guest.rs',
    'crates/romi-hv/tests/linux_boot_guest.rs',
    'crates/romi-hv/tests/public_api.rs',
    'docs/third-party.md',
    'docs/threat-model/v1.md',
    'docs/design/tokens.json',
    'docs/design/component-inventory.md',
    'docs/adr/ADR-0001-process-isolation.md',
    'docs/adr/ADR-0002-hypervisor-trait-kvm-whp.md',
    'docs/adr/ADR-0003-rvd-disk-format-v1.md',
    'docs/adr/ADR-0004-ipc-and-framebuffer-transport.md',
    'docs/adr/ADR-0005-qt6-ui-boundary-and-wireframe-gate.md',
    'docs/adr/ADR-0006-third-party-dependencies-and-sbom.md',
    'docs/adr/ADR-0007-windows-lazy-memory-restore.md',
    'docs/adr/ADR-0008-kvm-whp-ffi-strategy.md',
    'docs/adr/ADR-0009-interrupts-and-timers-strategy.md',
    'docs/adr/ADR-0010-ci-guest-linux-kernel-and-initramfs.md',
    'docs/adr/ADR-0011-whp-mmio-instruction-decoding.md',
    'docs/adr/ADR-0012-platform-tables-mp-vs-acpi.md',
    'tools/deny.toml',
    'tools/guest-kernel/romi-m1-x86_64.config',
    'tools/guest-kernel/init.c',
    'tools/guest-kernel/NOTICE.GPL-2.0.txt',
    '.github/workflows/ci.yml',
    '.github/workflows/format.yml',
    '.github/workflows/format-fix.yml',
    '.github/workflows/virt-probe.yml',
    'docs/design/wireframes/01-main-window.svg',
    'docs/design/wireframes/02-vm-console.svg',
    'docs/design/wireframes/03-vm-settings.svg',
    'docs/design/wireframes/04-virtual-network-editor.svg',
    'docs/design/wireframes/05-snapshot-manager.svg',
    'docs/design/wireframes/06-new-vm-wizard.svg',
    'docs/design/wireframes/07-preferences.svg',
    'docs/design/wireframes/08-about-developer.svg',
    'docs/design/brand/romi-heart-color-light.svg',
    'docs/design/brand/romi-heart-color-dark.svg',
    'docs/design/brand/romi-heart-mono-light.svg',
    'docs/design/brand/romi-heart-mono-dark.svg',
    'docs/design/brand/romi-heart-small-color-light.svg',
    'docs/design/brand/romi-heart-small-color-dark.svg',
    'docs/design/brand/romi-heart-small-mono-light.svg',
    'docs/design/brand/romi-heart-small-mono-dark.svg',
    'package-lock.json',
  ];

  for (const rel of requiredFiles) {
    const abs = path.join(repoRoot, rel);
    assert.ok(fs.existsSync(abs), `Missing required artifact: ${rel}`);
    if (rel.endsWith('.svg')) {
      const content = fs.readFileSync(abs, 'utf8');
      assert.ok(content.includes('<svg') && content.includes('xmlns="http://www.w3.org/2000/svg"'), `Invalid standalone SVG: ${rel}`);
      assert.ok(!content.includes('🫀'), `Emoji leaked into SVG: ${rel}`);
    }
  }
});

test('repository ownership, CODEOWNERS, LICENSE, README, Cargo.toml, and package.json belong to Syed Hamza Ali Shah (@hamz5ashah)', () => {
  const pkg = JSON.parse(fs.readFileSync(path.join(repoRoot, 'package.json'), 'utf8')) as {
    author?: string;
    scripts: Record<string, string>;
  };
  assert.ok(pkg.author?.includes('Syed Hamza Ali Shah'), 'package.json author must name Syed Hamza Ali Shah');
  assert.ok(pkg.scripts.dev.includes('--host=localhost'), `Expected dev script to bind --host=localhost, got: ${pkg.scripts.dev}`);

  const cargoToml = fs.readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8');
  assert.ok(cargoToml.includes('Syed Hamza Ali Shah'), 'Cargo.toml authors must name Syed Hamza Ali Shah');

  const codeowners = fs.readFileSync(path.join(repoRoot, '.github/CODEOWNERS'), 'utf8');
  assert.match(codeowners, /^\*\s+@hamz5ashah\s*$/m, '.github/CODEOWNERS must list * @hamz5ashah');

  for (const rel of ['about.toml', 'LICENSE', 'CHARTER.md', 'SECURITY.md', 'README.md']) {
    const content = fs.readFileSync(path.join(repoRoot, rel), 'utf8');
    assert.ok(content.includes('Copyright (c) 2026 Syed Hamza Ali Shah'), `${rel} must include Copyright (c) 2026 Syed Hamza Ali Shah`);
  }
});

test('simplified small-size heart (16/24/32 px) omits inner vessel lines, uses thicker shapes, and is used in About wireframe', async () => {
  const { generateRomiHeartSvgSource, getHeartPalette } = await import('../components/RomiHeartMark');
  const p = getHeartPalette('color-light');

  for (const sz of [16, 24, 32]) {
    const svg = generateRomiHeartSvgSource(sz, 'color-light');
    assert.ok(svg.includes('data-heart-tier="small"'), `Expected small tier at ${sz}px`);
    assert.equal(svg.includes(p.coronary), false, `Small heart at ${sz}px must have zero inner coronary lines`);
    assert.ok(svg.includes('stroke-width="3.6"') && svg.includes('stroke-width="6.6"'), `Small heart at ${sz}px must use thicker strokes`);
  }

  const detailed = generateRomiHeartSvgSource(64, 'color-light');
  assert.ok(detailed.includes('data-heart-tier="detailed"'), 'Expected detailed tier at 64px');
  assert.ok(detailed.includes(p.coronary), 'Detailed heart should include inner coronary vessel lines');

  const aboutWireframe = fs.readFileSync(path.join(repoRoot, 'docs/design/wireframes/08-about-developer.svg'), 'utf8');
  assert.ok(aboutWireframe.includes('data-heart-tier="small"'), 'About wireframe must embed the simplified small-size heart');
});

test('CI workflow pins every uses: entry to a 40-char commit SHA, checks /dev/kvm conditionally, and workflows never write commits', () => {
  const ci = fs.readFileSync(path.join(repoRoot, '.github/workflows/ci.yml'), 'utf8');
  const usesLines = ci
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.startsWith('uses:') || l.startsWith('- uses:'));

  assert.ok(usesLines.length >= 6, 'Expected at least 6 GitHub Actions uses: entries');
  for (const line of usesLines) {
    assert.match(
      line,
      /uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+@[0-9a-f]{40}(\s+#.*)?$/,
      `GitHub Action must be pinned to a 40-char commit SHA: ${line}`
    );
  }

  for (const requiredStep of [
    'workflow_dispatch:',
    'prepare-guest-kernel',
    'KERNEL_VER="6.12.107"',
    'torvalds@kernel.org',
    'gregkh@kernel.org',
    'romi-m1-guest-kernel',
    'SHA256SUMS',
    'ubuntu-24.04',
    'windows-2025',
    'cargo fmt --all',
    'cargo clippy --workspace --all-targets -- -D warnings',
    'cargo build --workspace --all-targets',
    'if [ -e /dev/kvm ]',
    'kvm_real_mode_guest_prints_ok_and_halts',
    'HypervisorPlatform',
    'WHvGetCapability',
    '--test whp_guest',
    '--test long_mode_guest',
    '--test uart_guest',
    '--test mmio_guest',
    '--test interrupt_guest',
    '--test linux_boot_guest',
    'OK64\\n',
    'UART\\n',
    'MMIO64\\n',
    'IRQ\\n',
    'TICK\\n',
    'PIT\\n',
    'ROMI INIT OK\\n',
    'pit_irq0_ticks_without_exits',
    'M1-02 UART evidence',
    'M1-03 MMIO widths evidence',
    'M1-03 UART IRQ4 evidence',
    'M1-03 LAPIC timer evidence',
    'M1-04 PIT IRQ0 no-exit evidence',
    'M1-04 Linux boot evidence',
    'ROMI_REQUIRE_HV',
    '--nocapture',
    'SKIPPED:',
    'cargo test --workspace -- --test-threads=1',
    '--test-threads=1',
    'test result: ok. 1 passed',
    'Select-String -Path',
    '-SimpleMatch -CaseSensitive',
    'cargo-deny-action',
    'rustsec/audit-check',
  ]) {
    assert.ok(ci.includes(requiredStep), `Expected ci.yml to include "${requiredStep}"`);
  }
  assert.equal(/cargo\s+fmt\s+--all\s+--\s+--check/.test(ci), false, 'ci.yml should run cargo fmt --all without --check');
  assert.equal(/grep\s+-F[xq]*x/.test(ci), false, 'ci.yml must not anchor GUEST OUTPUT checks with grep -x');
  assert.equal(/\.Trim\(\)\s*-eq\s*'GUEST OUTPUT:/.test(ci), false, 'ci.yml must not require exact full-line Trim() -eq for GUEST OUTPUT');
  for (const label of ['OK\\n', 'OK64\\n', 'UART\\n', 'MMIO64\\n', 'IRQ\\n', 'TICK\\n', 'PIT\\n', 'ROMI INIT OK\\n']) {
    assert.ok(
      ci.includes(`grep -Fq 'GUEST OUTPUT: "${label}"'`) && ci.includes(`grep -F 'GUEST OUTPUT: "${label}"'`),
      `ci.yml Ubuntu steps must match GUEST OUTPUT: "${label}" using grep -F substring search`
    );
    assert.ok(
      ci.includes(`-Pattern 'GUEST OUTPUT: "${label}"' -SimpleMatch -CaseSensitive`),
      `ci.yml Windows steps must match GUEST OUTPUT: "${label}" using Select-String -SimpleMatch`
    );
  }

  const virtProbe = fs.readFileSync(path.join(repoRoot, '.github/workflows/virt-probe.yml'), 'utf8');
  const probeUses = virtProbe
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.startsWith('uses:') || l.startsWith('- uses:'));
  assert.deepEqual(probeUses, [], 'virt-probe.yml must use run steps only with zero third-party actions');
  assert.ok(virtProbe.includes('workflow_dispatch'), 'virt-probe.yml must use workflow_dispatch');
  assert.ok(virtProbe.includes('/dev/kvm') && virtProbe.includes('vmx|svm'), 'virt-probe.yml must probe KVM and CPU flags on Linux');
  assert.ok(virtProbe.includes('HypervisorPlatform') && virtProbe.includes('VirtualizationFirmwareEnabled'), 'virt-probe.yml must probe WHP and firmware virt on Windows');

  const formatYml = fs.readFileSync(path.join(repoRoot, '.github/workflows/format.yml'), 'utf8');
  const formatUses = formatYml
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.startsWith('uses:') || l.startsWith('- uses:'));
  assert.deepEqual(
    formatUses,
    ['- uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4.4.0'],
    'format.yml must use only the pinned actions/checkout SHA from ci.yml'
  );
  assert.ok(formatYml.includes('workflow_dispatch:') && !formatYml.includes('push:') && !formatYml.includes('pull_request:'));
  assert.ok(formatYml.includes('contents: read'));
  assert.ok(formatYml.includes('runs-on: ubuntu-24.04'));
  assert.ok(formatYml.includes('rust-toolchain.toml') && formatYml.includes('rustup toolchain install'));
  assert.ok(formatYml.includes('cargo fmt --all -- --check'));

  const workflowDir = path.join(repoRoot, '.github/workflows');
  const workflowFiles = fs.readdirSync(workflowDir).map((wf) => ({
    name: wf,
    content: fs.readFileSync(path.join(workflowDir, wf), 'utf8'),
  }));
  const formatFix = workflowFiles.find((wf) => wf.name === 'format-fix.yml');
  assert.ok(formatFix, 'Expected .github/workflows/format-fix.yml to exist');
  const otherWorkflows = workflowFiles.filter((wf) => wf.name !== 'format-fix.yml');
  assertValidFormatFixWorkflow(formatFix.content, otherWorkflows);

  const toolchainToml = fs.readFileSync(path.join(repoRoot, 'rust-toolchain.toml'), 'utf8');
  const channelMatch = toolchainToml.match(/channel = "(\d+)\.(\d+)\.(\d+)"/);
  assert.ok(channelMatch, 'rust-toolchain.toml must pin an exact x.y.z version, not "stable"');
  const minor = Number(channelMatch[2]);
  assert.ok(Number(channelMatch[1]) > 1 || minor >= 95, `Pinned Rust version must be >= 1.95 for cargo-audit, got ${channelMatch[0]}`);
  assert.ok(toolchainToml.includes('"rustfmt"') && toolchainToml.includes('"clippy"'));
  assert.ok(ci.includes('rust-toolchain.toml'), 'ci.yml should resolve exact channel from rust-toolchain.toml');
  assert.ok(ci.includes('rustsec/audit-check@69366f33c96575abad1ee0dba8212993eecbe998'), 'ci.yml must keep cargo-audit intact');
});

function assertValidFormatFixWorkflow(
  formatFixContent: string,
  otherWorkflows: Array<{ name: string; content: string }>
): void {
  for (const wf of otherWorkflows) {
    assert.equal(
      /\bgit\s+(commit|push)\b/i.test(wf.content),
      false,
      `${wf.name} must never run git commit or git push`
    );
    assert.equal(
      /contents:\s*write/i.test(wf.content),
      false,
      `${wf.name} must not request contents: write`
    );
    assert.equal(
      /auto-commit|add-and-commit/i.test(wf.content),
      false,
      `${wf.name} must not use an auto-commit action`
    );
  }

  assert.equal(
    /auto-commit|add-and-commit/i.test(formatFixContent),
    false,
    'format-fix.yml must not use an auto-commit action'
  );

  // Trigger must be workflow_dispatch and strictly main/Rust-scoped push (never PR/schedule).
  const lines = formatFixContent.split(/\r?\n/);
  const onIdx = lines.findIndex((l) => /^on:\s*/.test(l));
  assert.ok(onIdx !== -1, 'format-fix.yml must define an on: trigger');
  const onBlockLines = [lines[onIdx]];
  for (let i = onIdx + 1; i < lines.length; i += 1) {
    if (/^[A-Za-z0-9_-]+:/.test(lines[i])) break;
    onBlockLines.push(lines[i]);
  }
  const onBlock = onBlockLines.join('\n');
  assert.match(onBlock, /\bworkflow_dispatch\b/, 'format-fix.yml trigger must support workflow_dispatch');
  assert.equal(
    /\b(pull_request|pull_request_target|schedule|workflow_call|workflow_run)\b/.test(onBlock),
    false,
    'format-fix.yml must never trigger on pull_request, schedule, workflow_call, or workflow_run'
  );
  if (/\bpush\b/.test(onBlock)) {
    assert.match(
      onBlock,
      /branches:\s*\[main\]/,
      'format-fix.yml push trigger must stay scoped to branches: [main]'
    );
    assert.match(onBlock, /\bpaths:/, 'format-fix.yml push trigger must restrict paths');
    for (const requiredGlob of [
      '"**/*.rs"',
      '"Cargo.toml"',
      '"**/Cargo.toml"',
      '"Cargo.lock"',
      '"rust-toolchain.toml"',
    ]) {
      assert.ok(
        onBlock.includes(requiredGlob),
        `format-fix.yml push paths must include ${requiredGlob}`
      );
    }
  }

  assert.ok(
    formatFixContent.includes("if: github.actor != 'github-actions[bot]'"),
    'format-fix.yml must guard against self-triggering on github-actions[bot]'
  );

  // Steps must run `cargo fmt --all` (without --check) before any git commit.
  const fmtMatch = formatFixContent.match(/\bcargo\s+fmt\s+--all(?!\s+--\s+--check)\b/);
  const commitMatch = formatFixContent.match(/\bgit\s+commit\b/);
  assert.ok(fmtMatch?.index !== undefined, 'format-fix.yml must run cargo fmt --all');
  assert.ok(
    commitMatch?.index === undefined || fmtMatch.index < commitMatch.index,
    'format-fix.yml must run cargo fmt --all before any git commit'
  );

  // Any git commit must use the exact commit message "Apply rustfmt (Linux)" and rebase before push.
  const commitLines = lines.filter((l) => /\bgit\s+commit\b/.test(l));
  assert.ok(commitLines.length > 0, 'format-fix.yml must contain the rustfmt commit step');
  for (const commitLine of commitLines) {
    assert.ok(
      commitLine.includes('"Apply rustfmt (Linux)"'),
      `format-fix.yml commit message must be "Apply rustfmt (Linux)", got: ${commitLine.trim()}`
    );
  }
  assert.ok(
    formatFixContent.includes('git pull --rebase'),
    'format-fix.yml must run git pull --rebase before pushing'
  );
  assert.ok(
    formatFixContent.includes('actions: write') && formatFixContent.includes('gh workflow run ci.yml --ref main'),
    'format-fix.yml must trigger ci.yml on main with actions: write after pushing format fixes'
  );

  // Every uses: in format-fix.yml must be pinned to a 40-char SHA.
  const usesLines = lines
    .map((l) => l.trim())
    .filter((l) => l.startsWith('uses:') || l.startsWith('- uses:'));
  assert.ok(usesLines.length >= 1, 'Expected at least 1 pinned uses: entry in format-fix.yml');
  for (const line of usesLines) {
    assert.match(
      line,
      /uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+@[0-9a-f]{40}(\s+#.*)?$/,
      `format-fix.yml action must be pinned to a 40-char commit SHA: ${line}`
    );
  }
}

test('format-fix.yml commit exception fails if any safety condition is broken', () => {
  const workflowDir = path.join(repoRoot, '.github/workflows');
  const formatFix = fs.readFileSync(path.join(workflowDir, 'format-fix.yml'), 'utf8');
  const otherWorkflows = fs
    .readdirSync(workflowDir)
    .filter((wf) => wf !== 'format-fix.yml')
    .map((wf) => ({
      name: wf,
      content: fs.readFileSync(path.join(workflowDir, wf), 'utf8'),
    }));

  assertValidFormatFixWorkflow(formatFix, otherWorkflows);

  // 1. Trigger widened beyond main/Rust paths (pull_request / schedule / unrestricted push)
  assert.throws(() =>
    assertValidFormatFixWorkflow(
      formatFix.replace('workflow_dispatch:', 'workflow_dispatch:\n  pull_request:'),
      otherWorkflows
    )
  );
  assert.throws(() =>
    assertValidFormatFixWorkflow(
      formatFix.replace('workflow_dispatch:', 'workflow_dispatch:\n  schedule:\n    - cron: "0 0 * * *"'),
      otherWorkflows
    )
  );
  assert.throws(() =>
    assertValidFormatFixWorkflow(formatFix.replace('branches: [main]', 'branches: ["*"]'), otherWorkflows)
  );
  assert.throws(() =>
    assertValidFormatFixWorkflow(formatFix.replace('- "rust-toolchain.toml"', ''), otherWorkflows)
  );
  assert.throws(() =>
    assertValidFormatFixWorkflow(
      formatFix.replace("if: github.actor != 'github-actions[bot]'", 'if: always()'),
      otherWorkflows
    )
  );

  // 2. Another workflow gains contents: write
  assert.throws(() =>
    assertValidFormatFixWorkflow(formatFix, [
      ...otherWorkflows,
      { name: 'rogue.yml', content: 'permissions:\n  contents: write\n' },
    ])
  );

  // 3. Commit happens before `cargo fmt --all`, rebase omitted, or fmt step missing
  assert.throws(() =>
    assertValidFormatFixWorkflow(formatFix.replace('cargo fmt --all', 'echo skip'), otherWorkflows)
  );
  assert.throws(() =>
    assertValidFormatFixWorkflow(formatFix.replace('git pull --rebase', 'true'), otherWorkflows)
  );
  assert.throws(() =>
    assertValidFormatFixWorkflow(
      formatFix
        .replace('cargo fmt --all', 'echo placeholder')
        .replace('git push', 'git push\n      - run: cargo fmt --all'),
      otherWorkflows
    )
  );

  // 4. Commit message altered or CI dispatch omitted
  assert.throws(() =>
    assertValidFormatFixWorkflow(
      formatFix.replace('"Apply rustfmt (Linux)"', '"chore: autoformat"'),
      otherWorkflows
    )
  );
  assert.throws(() =>
    assertValidFormatFixWorkflow(
      formatFix.replace('gh workflow run ci.yml --ref main', 'echo done'),
      otherWorkflows
    )
  );

  // 5. Unpinned uses: tag
  assert.throws(() =>
    assertValidFormatFixWorkflow(
      formatFix.replace('11d5960a326750d5838078e36cf38b85af677262', 'v4'),
      otherWorkflows
    )
  );
});

function assertValidRomiHvBaseDeps(baseDeps: string, workspaceVersion: string): void {
  const lines = baseDeps
    .split(/\r?\n/)
    .map((line) => line.replace(/#.*/, '').trim())
    .filter(Boolean);
  assert.equal(
    lines.length,
    1,
    `crates/romi-hv/Cargo.toml [dependencies] may only depend on internal romi-devices crate, got: ${baseDeps}`
  );

  const depMatch = lines[0].match(/^romi-devices\s*=\s*\{([^}]+)\}$/);
  assert.ok(
    depMatch,
    `crates/romi-hv/Cargo.toml [dependencies] may only depend on internal romi-devices crate, got: ${lines[0]}`
  );

  const attrs = new Map<string, string>();
  for (const part of depMatch[1].split(',').map((p) => p.trim()).filter(Boolean)) {
    const kv = part.match(/^([A-Za-z0-9_-]+)\s*=\s*"([^"]+)"$/);
    assert.ok(kv, `Unexpected attribute in romi-devices dependency: ${part}`);
    assert.equal(attrs.has(kv[1]), false, `Duplicate attribute in romi-devices dependency: ${kv[1]}`);
    attrs.set(kv[1], kv[2]);
  }

  for (const key of attrs.keys()) {
    assert.ok(
      key === 'path' || key === 'version',
      `Unexpected attribute "${key}" in romi-devices dependency (only path and version allowed)`
    );
  }
  assert.equal(attrs.get('path'), '../romi-devices', 'romi-devices path must be "../romi-devices"');
  if (attrs.has('version')) {
    assert.equal(
      attrs.get('version'),
      workspaceVersion,
      `romi-devices version must equal workspace version (${workspaceVersion})`
    );
  }
}

test('crates/romi-hv gates windows-sys to Windows only, forbids unsafe outside kvm/whp, implements KVM + WHP OK\\n tests, and tracks honest status', async () => {
  const rootCargo = fs.readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8');
  const workspacePkgSection = rootCargo.split('[workspace.package]')[1] ?? '';
  const workspaceVersionMatch = workspacePkgSection.match(/^\s*version\s*=\s*"([^"]+)"/m);
  assert.ok(workspaceVersionMatch, 'Root Cargo.toml [workspace.package] must define version');
  const workspaceVersion = workspaceVersionMatch[1];

  const devCargo = fs.readFileSync(path.join(repoRoot, 'crates/romi-devices/Cargo.toml'), 'utf8');
  const devBaseDeps = (devCargo.split('[dependencies]')[1] ?? '').trim();
  assert.equal(devBaseDeps, '', 'crates/romi-devices/Cargo.toml [dependencies] must stay empty');

  const hvCargo = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/Cargo.toml'), 'utf8');
  const [beforeWinDeps, winDepsSection = ''] = hvCargo.split("[target.'cfg(target_os = \"windows\")'.dependencies]");
  const baseDeps = (beforeWinDeps.split('[dependencies]')[1] ?? '').trim();
  assertValidRomiHvBaseDeps(baseDeps, workspaceVersion);
  assertValidRomiHvBaseDeps(`romi-devices = { path = "../romi-devices", version = "${workspaceVersion}" }`, workspaceVersion);
  assert.throws(() => assertValidRomiHvBaseDeps('serde = "1.0"', workspaceVersion));
  assert.throws(() =>
    assertValidRomiHvBaseDeps(
      `romi-devices = { path = "../romi-devices", version = "${workspaceVersion}" }\nlibc = "0.2"`,
      workspaceVersion
    )
  );
  assert.throws(() =>
    assertValidRomiHvBaseDeps('romi-devices = { path = "../romi-devices", version = "*" }', workspaceVersion)
  );
  assert.throws(() =>
    assertValidRomiHvBaseDeps('romi-devices = { path = "../other", version = "0.1.0" }', workspaceVersion)
  );
  assert.ok(winDepsSection.includes('windows-sys'), 'Expected windows-sys under Windows target dependencies');

  const forbidModules = [
    'crates/romi-devices/src/lib.rs',
    'crates/romi-devices/src/cmos.rs',
    'crates/romi-devices/src/pio.rs',
    'crates/romi-devices/src/mmio.rs',
    'crates/romi-devices/src/ioapic.rs',
    'crates/romi-devices/src/kbd8042.rs',
    'crates/romi-devices/src/pic.rs',
    'crates/romi-devices/src/pit.rs',
    'crates/romi-devices/src/sysctrl.rs',
    'crates/romi-devices/src/uart.rs',
    'crates/romi-hv/src/error.rs',
    'crates/romi-hv/src/linux_boot.rs',
    'crates/romi-hv/src/memory.rs',
    'crates/romi-hv/src/mmio_decode.rs',
    'crates/romi-hv/src/pit_timer.rs',
    'crates/romi-hv/src/regs.rs',
    'crates/romi-hv/src/traits.rs',
    'crates/romi-hv/src/conformance.rs',
    'crates/romi-hv/src/mock.rs',
    'crates/romi-hv/tests/kvm_guest.rs',
    'crates/romi-hv/tests/whp_guest.rs',
    'crates/romi-hv/tests/long_mode_guest.rs',
    'crates/romi-hv/tests/uart_guest.rs',
    'crates/romi-hv/tests/mmio_guest.rs',
    'crates/romi-hv/tests/interrupt_guest.rs',
    'crates/romi-hv/tests/linux_boot_guest.rs',
    'crates/romi-hv/tests/public_api.rs',
  ];
  for (const rel of forbidModules) {
    const src = fs.readFileSync(path.join(repoRoot, rel), 'utf8');
    assert.ok(src.includes('#![forbid(unsafe_code)]'), `${rel} must enforce #![forbid(unsafe_code)]`);
  }

  const libRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/src/lib.rs'), 'utf8');
  assert.match(libRs, /#\[cfg\(test\)\]\s*mod mock;/, 'Mock module must remain strictly gated behind #[cfg(test)]');
  assert.match(libRs, /#\[cfg\(target_os = "linux"\)\]\s*pub mod kvm;/);
  assert.match(libRs, /#\[cfg\(target_os = "windows"\)\]\s*pub mod whp;/);

  const kvmRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/src/kvm.rs'), 'utf8');
  assert.equal(kvmRs.match(/STUB\(romi\):[a-z0-9-]+/g), null, 'kvm.rs should have zero STUB(romi) markers after M0-09 implementation');
  assert.ok(kvmRs.includes('SAFETY:'), 'kvm.rs must document every unsafe block with a SAFETY comment');
  assert.ok(kvmRs.includes('KVM_CHECK_EXTENSION'), 'kvm.rs must audit and support KVM_CHECK_EXTENSION');
  assert.ok(kvmRs.includes('KVM_CAP_SPLIT_IRQCHIP'), 'kvm.rs must support KVM_CAP_SPLIT_IRQCHIP for M1-03');
  assert.ok(kvmRs.includes('KVM_SIGNAL_MSI'), 'kvm.rs must support KVM_SIGNAL_MSI for M1-03');
  assert.ok(kvmRs.includes('KVM_EXIT_IOAPIC_EOI'), 'kvm.rs must handle KVM_EXIT_IOAPIC_EOI');
  assert.ok(kvmRs.includes('patch_cpuid_for_vcpu'), 'kvm.rs must set per-vCPU CPUID APIC IDs via patch_cpuid_for_vcpu');
  assert.ok(kvmRs.includes('complete_mmio_read'), 'kvm.rs must implement complete_mmio_read');
  assert.ok(kvmRs.includes('UnsupportedApiVersion'), 'kvm.rs must return typed UnsupportedApiVersion');
  assert.ok(kvmRs.includes('EINVAL in '), 'kvm.rs BackendFailure must format errno name and failing ioctl');
  assert.equal(
    /ioctl\([^,]+,\s*KVM_GET_API_VERSION\s*\)/.test(kvmRs),
    false,
    'KVM_GET_API_VERSION must never omit the third ioctl argument'
  );

  const kvmGuestTest = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/tests/kvm_guest.rs'), 'utf8');
  assert.ok(
    kvmGuestTest.includes('kvm_real_mode_guest_prints_ok_and_halts') &&
      kvmGuestTest.includes('assert_real_mode_com1_ok_and_hlt') &&
      kvmGuestTest.includes('b"OK\\n"') &&
      kvmGuestTest.includes('eprintln!("\\nGUEST OUTPUT:'),
    'kvm_guest.rs must verify the shared real-mode COM1 OK\\n payload and print GUEST OUTPUT on its own line'
  );

  const whpRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/src/whp.rs'), 'utf8');
  assert.equal(
    whpRs.match(/STUB\(romi\):[a-z0-9-]+/g),
    null,
    'whp.rs should have zero STUB(romi) markers after M1-03 MMIO decoder implementation'
  );
  assert.equal(whpRs.match(/#!?\[allow\(/g)?.length ?? 0, 1, 'whp.rs may only have the top-level #![allow(unsafe_code)]');
  assert.ok(whpRs.includes('SAFETY:'), 'whp.rs must document every unsafe block with a SAFETY comment');
  const errorRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/src/error.rs'), 'utf8');
  assert.ok(
    errorRs.includes('0x{hex:08X}') && errorRs.includes('0x{:08X}'),
    'error.rs must format BackendFailure codes as hex (0x{:08X}) in Display and Debug'
  );

  for (const whpSymbol of [
    'windows_sys',
    'WHvGetCapability',
    'WHvCreatePartition',
    'WHvSetupPartition',
    'WHvDeletePartition',
    'WHvMapGpaRange',
    'WHvUnmapGpaRange',
    'WHvCreateVirtualProcessor',
    'WHvRunVirtualProcessor',
    'WHvGetVirtualProcessorRegisters',
    'WHvSetVirtualProcessorRegisters',
    'WHvRequestInterrupt',
    'WHvPartitionPropertyCodeLocalApicEmulationMode',
    'WHvX64LocalApicEmulationModeXApic',
    'WHvRunVpExitReasonX64ApicEoi',
    'ERROR_VID_PARTITION_ALREADY_EXISTS',
    'lapic_partition_maps_ram_at_zero_and_rejects_apic_page_mapping',
    'decode_mmio_mov',
    'complete_mmio_read',
  ]) {
    assert.ok(whpRs.includes(whpSymbol), `whp.rs must use ${whpSymbol}`);
  }

  const whpGuestTest = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/tests/whp_guest.rs'), 'utf8');
  assert.ok(
    whpGuestTest.includes('whp_real_mode_guest_prints_ok_and_halts') &&
      whpGuestTest.includes('ROMI_REQUIRE_HV') &&
      whpGuestTest.includes('WHvCapabilityCodeHypervisorPresent') &&
      whpGuestTest.includes('eprintln!("SKIPPED:') &&
      whpGuestTest.includes('eprintln!("\\nGUEST OUTPUT:') &&
      whpGuestTest.includes('assert_real_mode_com1_ok_and_hlt') &&
      whpGuestTest.includes('b"OK\\n"'),
    'whp_guest.rs must enforce ROMI_REQUIRE_HV=1, eprintln SKIPPED if allowed, use shared helper, and print GUEST OUTPUT on its own line'
  );

  const longModeGuestTest = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/tests/long_mode_guest.rs'), 'utf8');
  assert.ok(
    longModeGuestTest.includes('assert_long_mode_com1_pio_and_hlt') &&
      longModeGuestTest.includes('ROMI_REQUIRE_HV') &&
      longModeGuestTest.includes('eprintln!("\\nGUEST OUTPUT:'),
    'long_mode_guest.rs must run shared assert_long_mode_com1_pio_and_hlt and print GUEST OUTPUT on its own line'
  );

  const uartGuestTest = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/tests/uart_guest.rs'), 'utf8');
  assert.ok(
    uartGuestTest.includes('assert_real_mode_uart_lsr_polling_and_hlt') &&
      uartGuestTest.includes('ROMI_REQUIRE_HV') &&
      uartGuestTest.includes('eprintln!("\\nGUEST OUTPUT:'),
    'uart_guest.rs must run shared assert_real_mode_uart_lsr_polling_and_hlt and print GUEST OUTPUT on its own line'
  );

  const mmioGuestTest = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/tests/mmio_guest.rs'), 'utf8');
  assert.ok(
    mmioGuestTest.includes('assert_mmio_read_write_widths') &&
      mmioGuestTest.includes('ROMI_REQUIRE_HV') &&
      mmioGuestTest.includes('eprintln!("\\nGUEST OUTPUT:'),
    'mmio_guest.rs must run shared assert_mmio_read_write_widths and print GUEST OUTPUT on its own line'
  );

  const interruptGuestTest = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/tests/interrupt_guest.rs'), 'utf8');
  assert.ok(
    interruptGuestTest.includes('assert_uart_thre_irq_wakes_hlt_and_prints_irq') &&
      interruptGuestTest.includes('assert_lapic_oneshot_timer_wakes_hlt_and_prints_tick') &&
      interruptGuestTest.includes('assert_pit_irq0_ticks_without_exits') &&
      interruptGuestTest.includes('pit_irq0_ticks_without_exits') &&
      interruptGuestTest.includes('b"PIT\\n"') &&
      interruptGuestTest.includes('ROMI_REQUIRE_HV') &&
      interruptGuestTest.includes('eprintln!("\\nGUEST OUTPUT:'),
    'interrupt_guest.rs must run shared IRQ4, LAPIC timer, and no-exit PIT IRQ0 tests and print GUEST OUTPUT on its own line'
  );

  const linuxBootGuestTest = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/tests/linux_boot_guest.rs'), 'utf8');
  assert.ok(
    linuxBootGuestTest.includes('boot_linux_to_init') &&
      linuxBootGuestTest.includes('ROMI_REQUIRE_HV') &&
      linuxBootGuestTest.includes('ROMI_TEST_KERNEL') &&
      linuxBootGuestTest.includes('ROMI_TEST_INITRAMFS') &&
      linuxBootGuestTest.includes('ROMI INIT OK') &&
      linuxBootGuestTest.includes('eprintln!("\\nGUEST OUTPUT:'),
    'linux_boot_guest.rs must run shared boot_linux_to_init and print GUEST OUTPUT on its own line'
  );

  const devicesLibRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-devices/src/lib.rs'), 'utf8');
  assert.ok(
    devicesLibRs.includes('CmosRtc') &&
      devicesLibRs.includes('FastA20ResetPort92') &&
      devicesLibRs.includes('Kbd8042') &&
      devicesLibRs.includes('MmioBus') &&
      devicesLibRs.includes('Ioapic') &&
      devicesLibRs.includes('Pit8254') &&
      devicesLibRs.includes('PitClock') &&
      devicesLibRs.includes('InstantPitClock') &&
      devicesLibRs.includes('FakePitClock') &&
      devicesLibRs.includes('Pic8259') &&
      devicesLibRs.includes('PortIoBus') &&
      devicesLibRs.includes('SystemControlPortB') &&
      devicesLibRs.includes('Uart16550'),
    'crates/romi-devices/src/lib.rs must export PC platform stubs alongside clock-driven PIT/bus/APIC/PIC/UART models'
  );

  const pitRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-devices/src/pit.rs'), 'utf8');
  assert.ok(
    pitRs.includes('trait PitClock') &&
      pitRs.includes('InstantPitClock') &&
      pitRs.includes('FakePitClock') &&
      pitRs.includes('sync_to_clock') &&
      pitRs.includes('refresh_bit') &&
      pitRs.includes('next_irq0_delay') &&
      pitRs.includes('irq0_epoch'),
    'pit.rs must implement clock-driven lazy PIT updates, FakePitClock, InstantPitClock, and IRQ0 waker hooks'
  );

  const sysctrlRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-devices/src/sysctrl.rs'), 'utf8');
  assert.ok(
    sysctrlRs.includes('refresh_bit') && sysctrlRs.includes('0x10_u8') && sysctrlRs.includes('0x20_u8'),
    'sysctrl.rs must expose refresh bit 4 (0x10) and PIT Channel 2 OUT2 bit 5 (0x20) on port 0x61'
  );

  const pitTimerRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/src/pit_timer.rs'), 'utf8');
  assert.ok(
    pitTimerRs.includes('PitIrq0Thread') &&
      pitTimerRs.includes('InterruptInjector') &&
      pitTimerRs.includes('"pit-irq0"') &&
      pitTimerRs.includes('PIT_IRQ0_GSI_PIN'),
    'pit_timer.rs must implement the async pit-irq0 background thread over InterruptInjector'
  );

  const conformanceRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/src/conformance.rs'), 'utf8');
  assert.ok(
    conformanceRs.includes('assert_long_mode_com1_pio_and_hlt') &&
      conformanceRs.includes('b"OK64\\n"') &&
      conformanceRs.includes('run_until_halt') &&
      conformanceRs.includes('assert_real_mode_uart_lsr_polling_and_hlt') &&
      conformanceRs.includes('assert_mmio_read_write_widths') &&
      conformanceRs.includes('b"MMIO64\\n"') &&
      conformanceRs.includes('assert_uart_thre_irq_wakes_hlt_and_prints_irq') &&
      conformanceRs.includes('b"IRQ\\n"') &&
      conformanceRs.includes('assert_lapic_oneshot_timer_wakes_hlt_and_prints_tick') &&
      conformanceRs.includes('b"TICK\\n"') &&
      conformanceRs.includes('assert_pit_irq0_ticks_without_exits') &&
      conformanceRs.includes('b"PIT\\n"') &&
      conformanceRs.includes('PitIrq0Thread') &&
      conformanceRs.includes('ioapic_pin2_redir') &&
      conformanceRs.includes('irq0_pulses_delivered') &&
      conformanceRs.includes('injected_interrupt_count') &&
      conformanceRs.includes('boot_linux_to_init') &&
      conformanceRs.includes('b"ROMI INIT OK"') &&
      conformanceRs.includes('PortIoBus') &&
      conformanceRs.includes('MmioBus') &&
      conformanceRs.includes('Ioapic') &&
      conformanceRs.includes('Uart16550'),
    'conformance.rs must route M1-02, M1-03, and M1-04 tests (including async PIT IRQ0 and diagnostics) through shared device buses and models'
  );

  const guestKernelConfig = fs.readFileSync(path.join(repoRoot, 'tools/guest-kernel/romi-m1-x86_64.config'), 'utf8');
  for (const cfg of [
    'CONFIG_64BIT=y',
    'CONFIG_RELOCATABLE=y',
    'CONFIG_PHYSICAL_ALIGN=0x200000',
    'CONFIG_SERIAL_8250_CONSOLE=y',
    'CONFIG_RD_GZIP=y',
    'CONFIG_X86_MPPARSE=y',
    'CONFIG_SHMEM=y',
    '# CONFIG_RANDOMIZE_BASE is not set',
    '# CONFIG_ACPI is not set',
  ]) {
    assert.ok(guestKernelConfig.includes(cfg), `tools/guest-kernel/romi-m1-x86_64.config must set ${cfg}`);
  }
  const ciYml = fs.readFileSync(path.join(repoRoot, '.github/workflows/ci.yml'), 'utf8');
  assert.ok(
    ciYml.includes('missing_opts=1') && ciYml.includes('KERNEL_CONFIG'),
    'ci.yml prepare-guest-kernel must fail on dropped fragment options and include KERNEL_CONFIG in the artifact'
  );
  const linuxBootRs = fs.readFileSync(path.join(repoRoot, 'crates/romi-hv/src/linux_boot.rs'), 'utf8');
  assert.ok(
    linuxBootRs.includes('relocatable_kernel == 0') ||
      (linuxBootRs.includes('relocatable_kernel != 0') &&
        linuxBootRs.includes('header_summary') &&
        linuxBootRs.includes('MIN_GUEST_RAM_SIZE: usize = 128 * 1024 * 1024')),
    'linux_boot.rs must support both relocatable and non-relocatable bzImages, require 128 MiB minimum RAM, and emit one-line header dumps'
  );
  const initC = fs.readFileSync(path.join(repoRoot, 'tools/guest-kernel/init.c'), 'utf8');
  assert.ok(
    initC.includes('ROMI INIT OK\\n') && initC.includes('SYS_reboot') && !initC.includes('#include <'),
    'tools/guest-kernel/init.c must emit ROMI INIT OK\\n and invoke raw syscalls with zero libc headers'
  );
  assert.equal(
    fs.existsSync(path.join(repoRoot, 'tools/guest-kernel/KERNEL_SHA256')),
    false,
    'tools/guest-kernel/KERNEL_SHA256 must not exist until the owner supplies verified sha256sums.asc digest'
  );

  const thirdPartyMd = fs.readFileSync(path.join(repoRoot, 'docs/third-party.md'), 'utf8');
  assert.ok(
    thirdPartyMd.includes('`libc`') && thirdPartyMd.includes('`windows-sys`'),
    'docs/third-party.md must document both libc and windows-sys exceptions'
  );

  const statusMd = fs.readFileSync(path.join(repoRoot, 'STATUS.md'), 'utf8');
  assert.ok(
    statusMd.includes('25b3d49') &&
      statusMd.includes('48307294230') &&
      statusMd.includes('48685424834') &&
      statusMd.includes('48708198487') &&
      statusMd.includes('48732973662') &&
      statusMd.includes('48918779000') &&
      statusMd.includes('0841efd') &&
      statusMd.includes('M1-01') &&
      statusMd.includes('M1-02') &&
      statusMd.includes('M1-03') &&
      statusMd.includes('M1-04') &&
      statusMd.includes('NOT a hypervisor backend'),
    'STATUS.md must link runs, track M1-01..M1-04, and note mock is not a backend'
  );
  assert.equal(statusMd.includes('STUB(romi):hv-whp-mmio-size'), false, 'STATUS.md must remove resolved hv-whp-mmio-size stub');
  assert.equal(statusMd.includes('STUB(romi):hv-whp-mmio-value'), false, 'STATUS.md must remove resolved hv-whp-mmio-value stub');

  const { STATUS_ITEMS, STUB_LEDGER } = await import('./status');

  const m06 = STATUS_ITEMS.find((i) => i.id === 'M0-06');
  const m08 = STATUS_ITEMS.find((i) => i.id === 'M0-08');
  const m09 = STATUS_ITEMS.find((i) => i.id === 'M0-09');
  const m10 = STATUS_ITEMS.find((i) => i.id === 'M0-10');
  const m11 = STATUS_ITEMS.find((i) => i.id === 'M1-01');
  const m12 = STATUS_ITEMS.find((i) => i.id === 'M1-02');
  const m13 = STATUS_ITEMS.find((i) => i.id === 'M1-03');
  const m14 = STATUS_ITEMS.find((i) => i.id === 'M1-04');
  assert.equal(m06?.status, 'In progress');
  assert.equal(m08?.status, 'Done (tested)');
  assert.equal(m09?.status, 'Done (tested)');
  assert.equal(m10?.status, 'Done (tested)');
  assert.equal(m11?.status, 'Done (tested)');
  assert.equal(m12?.status, 'Done (tested)');
  assert.equal(m13?.status, 'Done (tested)');
  assert.equal(m14?.status, 'In progress');
  assert.equal(
    STUB_LEDGER.some((s) => s.marker === 'STUB(romi):hv-whp-mmio-size' || s.marker === 'STUB(romi):hv-whp-mmio-value'),
    false,
    'Resolved WHP MMIO stub markers must not remain in STUB_LEDGER'
  );
});

test('zero hardcoded hex colors remain in design-studio components and views', () => {
  const dirs = [
    path.join(repoRoot, 'tools/design-studio/src/components'),
    path.join(repoRoot, 'tools/design-studio/src/views'),
  ];
  const hexPattern = /#[0-9a-fA-F]{3,8}\b/;
  for (const dir of dirs) {
    for (const file of fs.readdirSync(dir)) {
      if (!file.endsWith('.tsx') && !file.endsWith('.ts')) continue;
      const content = fs.readFileSync(path.join(dir, file), 'utf8');
      const match = content.match(hexPattern);
      assert.equal(
        match,
        null,
        `Hardcoded hex color ${match?.[0]} found in ${file}; consume generated tokens instead`
      );
    }
  }
});

const EXPECTED_PROPRIETARY_LICENSE = [
  'Copyright (c) 2026 Syed Hamza Ali Shah. All rights reserved.',
  "This source code is proprietary and confidential. This repository is publicly viewable only for building and testing the software. No license or permission is granted to use, copy, modify, merge, publish, distribute, sublicense, sell, or create derivative works from this software or any part of it without the prior written permission of the owner. This does not limit what GitHub's Terms of Service allow on the GitHub platform (viewing and forking within GitHub). This software is not open source.",
].join('\n');

const README_PROPRIETARY_FIRST_LINE =
  'Proprietary software. Source is publicly viewable for now; all rights reserved. Not open source.';

function listTrackedOrRepoFiles(root: string): string[] {
  if (fs.existsSync(path.join(root, '.git'))) {
    const raw = execFileSync('git', ['ls-files', '-z'], { cwd: root });
    return raw
      .toString('utf8')
      .split('\0')
      .filter((rel) => rel.length > 0 && fs.existsSync(path.join(root, rel)));
  }

  const skippedDirs = new Set(['node_modules', '.git', 'dist', 'target', '.playwright-cli']);
  const results: string[] = [];
  function walk(relDir: string): void {
    const absDir = relDir ? path.join(root, relDir) : root;
    for (const entry of fs.readdirSync(absDir, { withFileTypes: true })) {
      if (entry.isDirectory()) {
        if (!skippedDirs.has(entry.name)) {
          walk(relDir ? `${relDir}/${entry.name}` : entry.name);
        }
      } else if (entry.isFile()) {
        results.push(relDir ? `${relDir}/${entry.name}` : entry.name);
      }
    }
  }
  walk('');
  return results.sort();
}

function assertNoRomiApacheClaim(relPath: string, content: string): void {
  const normalizedRel = relPath.replace(/\\/g, '/');
  if (
    normalizedRel === 'package-lock.json' ||
    normalizedRel === 'Cargo.lock' ||
    normalizedRel === 'bun.lock' ||
    /\.(png|ico|icns|woff2?|ttf|exe|dll|so|dylib)$/i.test(normalizedRel)
  ) {
    return;
  }

  const apacheTag = 'Apache' + '-2.0';
  const apacheSpace = 'Apache' + ' 2.0';
  const apacheLicenseTitle = 'Apache' + ' License';
  const lines = content.split(/\r?\n/);

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    const lower = line.toLowerCase();
    const mentionsApache =
      lower.includes(apacheTag.toLowerCase()) ||
      lower.includes(apacheSpace.toLowerCase()) ||
      lower.includes(apacheLicenseTitle.toLowerCase());
    if (!mentionsApache) continue;

    // Only explicit third-party license lists/tables/ADRs may mention that third-party SPDX identifier.
    if (
      normalizedRel === 'tools/deny.toml' &&
      /^\s*"Apache-2\.0(?: WITH LLVM-exception)?",\s*$/.test(line)
    ) {
      continue;
    }
    if (
      normalizedRel === 'docs/third-party.md' &&
      line.trim().startsWith('|') &&
      (line.includes('Audited Cryptography') ||
        line.includes('Rust `std` + audited crate allow-list') ||
        line.includes('`libc`') ||
        line.includes('`windows-sys`'))
    ) {
      continue;
    }
    if (
      normalizedRel === 'docs/adr/ADR-0008-kvm-whp-ffi-strategy.md' &&
      (line.includes('`libc`') ||
        line.includes('`rust-vmm') ||
        line.includes('`windows-sys`') ||
        line.includes('Official Microsoft-generated pure FFI bindings'))
    ) {
      continue;
    }

    assert.fail(
      `Unexpected ${apacheTag} reference for Romi code in ${normalizedRel}:${i + 1}: ${line.trim()}`
    );
  }
}

function assertNoSensitiveFilenameOrSecret(relPath: string, content: string): void {
  const normalizedRel = relPath.replace(/\\/g, '/');
  const base = path.posix.basename(normalizedRel);
  if (base.startsWith('.env') || base.endsWith('.pem') || base.endsWith('.key')) {
    assert.fail(`Forbidden sensitive file in repository: ${normalizedRel}`);
  }

  const forbiddenTokens = ['BEGIN ' + 'PRIVATE KEY', 'ghp' + '_', 'github_' + 'pat_'];
  for (const token of forbiddenTokens) {
    if (content.includes(token)) {
      assert.fail(`Forbidden secret marker "${token}" found in ${normalizedRel}`);
    }
  }
}

test('Romi is proprietary: exact LICENSE, README notice, Cargo license-file/publish=false, cargo-deny private ignore, and third-party/ADR-0010 policies', () => {
  const licenseNormalized = fs.readFileSync(path.join(repoRoot, 'LICENSE'), 'utf8').replace(/\r\n/g, '\n');
  assert.equal(
    licenseNormalized.trimEnd(),
    EXPECTED_PROPRIETARY_LICENSE,
    'LICENSE must match the exact proprietary license text'
  );

  const readmeLines = fs.readFileSync(path.join(repoRoot, 'README.md'), 'utf8').split(/\r?\n/);
  assert.equal(
    readmeLines[0],
    README_PROPRIETARY_FIRST_LINE,
    'README.md first line must carry the exact proprietary software notice'
  );

  const pkg = JSON.parse(fs.readFileSync(path.join(repoRoot, 'package.json'), 'utf8')) as {
    private?: boolean;
    license?: string;
  };
  assert.equal(pkg.private, true, 'package.json must stay private: true');
  assert.equal(pkg.license, 'UNLICENSED', 'package.json must use license: "UNLICENSED"');

  const rootCargo = fs.readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8');
  assert.match(rootCargo, /^\s*license-file\s*=\s*"LICENSE"\s*$/m, 'Root Cargo.toml must set license-file = "LICENSE"');
  assert.equal(/^\s*license\s*=/m.test(rootCargo), false, 'Root Cargo.toml must not set an SPDX license field');
  assert.ok(rootCargo.includes('authors = ["Syed Hamza Ali Shah <syedhamzaalishah31324@gmail.com>"]'));

  const crateDirs = fs
    .readdirSync(path.join(repoRoot, 'crates'), { withFileTypes: true })
    .filter((d) => d.isDirectory())
    .map((d) => `crates/${d.name}`);
  assert.ok(crateDirs.length >= 2, 'Expected workspace crates under crates/');

  for (const crateRel of crateDirs) {
    assert.ok(rootCargo.includes(`"${crateRel}"`), `Workspace members must include ${crateRel}`);
    const crateCargo = fs.readFileSync(path.join(repoRoot, crateRel, 'Cargo.toml'), 'utf8');
    const pkgSection = (crateCargo.split('[dependencies]')[0] ?? crateCargo);
    assert.match(
      pkgSection,
      /^\s*license-file\.workspace\s*=\s*true\s*$/m,
      `${crateRel}/Cargo.toml must set license-file.workspace = true`
    );
    assert.equal(
      /^\s*license(\.workspace)?\s*=/m.test(pkgSection),
      false,
      `${crateRel}/Cargo.toml must not define license or license.workspace`
    );
    assert.match(
      pkgSection,
      /^\s*publish\s*=\s*false\s*$/m,
      `${crateRel}/Cargo.toml must set publish = false`
    );
  }

  const denyToml = fs.readFileSync(path.join(repoRoot, 'tools/deny.toml'), 'utf8');
  assert.match(
    denyToml,
    /\[licenses\.private\]\s+ignore\s*=\s*true/,
    'tools/deny.toml must skip unpublished workspace crates via [licenses.private] ignore = true'
  );
  const denyAllowMatch = denyToml.match(/allow\s*=\s*\[([\s\S]*?)\]/);
  assert.ok(denyAllowMatch, 'tools/deny.toml must keep its third-party allow list');
  assert.equal(/\b(GPL|AGPL)\b/i.test(denyAllowMatch[1]), false, 'tools/deny.toml must not allow GPL/AGPL');

  const thirdPartyMd = fs.readFileSync(path.join(repoRoot, 'docs/third-party.md'), 'utf8');
  for (const requiredComponent of [
    'Qt 6',
    'EDK II',
    'TPM 2.0',
    '`libc`',
    '`windows-sys`',
    'Ships in Romi products',
    'CI-only',
    'never distributed with Romi',
  ]) {
    assert.ok(thirdPartyMd.includes(requiredComponent), `docs/third-party.md must document ${requiredComponent}`);
  }

  const adr10 = fs.readFileSync(path.join(repoRoot, 'docs/adr/ADR-0010-ci-guest-linux-kernel-and-initramfs.md'), 'utf8');
  assert.ok(adr10.includes('Romi is proprietary'), 'ADR-0010 must state that Romi is proprietary');
  assert.ok(
    adr10.includes('never distributed with Romi') && adr10.includes('GPL-2.0') && adr10.includes('separate review'),
    'ADR-0010 must state kernel/initramfs are CI-only and GPL-2.0 applies if ever shipped'
  );
});

test('repository has zero disallowed SPDX license claims on Romi code and zero leaked .env*/pem/key/secret markers', () => {
  const files = listTrackedOrRepoFiles(repoRoot);
  assert.ok(files.length > 20, 'Expected tracked/repo files scan to inspect the repository');

  for (const rel of files) {
    const abs = path.join(repoRoot, rel);
    const buf = fs.readFileSync(abs);
    if (buf.includes(0)) continue;
    const text = buf.toString('utf8');
    assertNoRomiApacheClaim(rel, text);
    assertNoSensitiveFilenameOrSecret(rel, text);
  }

  // Negative checks proving the scanners catch regressions.
  assert.throws(() => assertNoRomiApacheClaim('README.md', '- **License:** ' + 'Apache' + '-2.0'));
  assert.throws(() => assertNoRomiApacheClaim('Cargo.toml', 'license = "' + 'Apache' + '-2.0"'));
  assert.throws(() => assertNoSensitiveFilenameOrSecret('.env', 'FOO=bar'));
  assert.throws(() => assertNoSensitiveFilenameOrSecret('.env.local', 'FOO=bar'));
  assert.throws(() => assertNoSensitiveFilenameOrSecret('certs/dev.pem', 'data'));
  assert.throws(() => assertNoSensitiveFilenameOrSecret('certs/server.key', 'data'));
  assert.throws(() => assertNoSensitiveFilenameOrSecret('src/leak.txt', '-----' + 'BEGIN ' + 'PRIVATE KEY-----'));
  assert.throws(() => assertNoSensitiveFilenameOrSecret('src/leak.txt', 'token=' + 'ghp' + '_example123'));
  assert.throws(() => assertNoSensitiveFilenameOrSecret('src/leak.txt', 'token=' + 'github_' + 'pat_example123'));
});

function isForbiddenGuestArtifactPath(relPath: string): boolean {
  const normalized = relPath.replace(/\\/g, '/');
  const base = path.posix.basename(normalized);
  return (
    base === 'bzImage' ||
    base === 'vmlinux' ||
    base.endsWith('.cpio') ||
    base.endsWith('.cpio.gz') ||
    base.endsWith('.img')
  );
}

test('ADR-0009, ADR-0010, ADR-0011, and ADR-0012 are Accepted with all owner conditions recorded', () => {
  const adr09 = fs.readFileSync(path.join(repoRoot, 'docs/adr/ADR-0009-interrupts-and-timers-strategy.md'), 'utf8');
  assert.match(adr09, /\*\*Status\*\*:\s*Accepted\s*\(2026-12-11,\s*Syed Hamza Ali Shah\)/);
  for (const requiredPhrase of [
    'Option 3',
    'M1-02',
    'M1-03',
    'M1-04',
    'edge-triggered legacy IRQs and MSI only',
    'WHV_INTERRUPT_TYPE',
    'no `ExtINT`',
    'ACPI MADT',
    'IRQ0 -> GSI2',
  ]) {
    assert.ok(adr09.includes(requiredPhrase), `ADR-0009 must record accepted condition: ${requiredPhrase}`);
  }

  const adr10 = fs.readFileSync(path.join(repoRoot, 'docs/adr/ADR-0010-ci-guest-linux-kernel-and-initramfs.md'), 'utf8');
  assert.match(adr10, /\*\*Status\*\*:\s*Accepted\s*\(2026-12-11,\s*Syed Hamza Ali Shah\)/);
  for (const requiredPhrase of [
    'Option C',
    '6.12.107',
    'TODO',
    'sha256sums.asc',
    'fail immediately on mismatch',
    'make tinyconfig',
    'merge_config.sh',
    'CONFIG_TTY',
    'CONFIG_RD_GZIP',
    '-nostdlib -static',
    'bzImage',
    'vmlinux',
    '*.cpio',
    '*.cpio.gz',
    '*.img',
  ]) {
    assert.ok(adr10.includes(requiredPhrase), `ADR-0010 must record accepted condition: ${requiredPhrase}`);
  }

  const adr11 = fs.readFileSync(path.join(repoRoot, 'docs/adr/ADR-0011-whp-mmio-instruction-decoding.md'), 'utf8');
  assert.match(adr11, /\*\*Status\*\*:\s*Accepted\s*\(2026-12-11,\s*Syed Hamza Ali Shah/);
  assert.ok(adr11.includes('WinHvEmulation') && adr11.includes('Option 2'), 'ADR-0011 must compare WinHvEmulation vs Option 2 MOV decoder');

  const adr12 = fs.readFileSync(path.join(repoRoot, 'docs/adr/ADR-0012-platform-tables-mp-vs-acpi.md'), 'utf8');
  assert.match(adr12, /\*\*Status\*\*:\s*Accepted\s*\(2026-12-11,\s*Syed Hamza Ali Shah/);
  for (const requiredPhrase of [
    'MultiProcessor (MP) Specification 1.4',
    '0xF0000',
    '0xFEC0_0000',
    'reboot=t',
    'CONFIG_ACPI=n',
  ]) {
    assert.ok(adr12.includes(requiredPhrase), `ADR-0012 must record decision condition: ${requiredPhrase}`);
  }
});

test('.gitignore excludes guest kernel/initramfs/disk binaries and zero such artifacts are tracked in repo', () => {
  const gitignore = fs.readFileSync(path.join(repoRoot, '.gitignore'), 'utf8');
  const ignoreLines = new Set(
    gitignore
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter((line) => line.length > 0 && !line.startsWith('#'))
  );
  for (const pattern of ['bzImage', 'vmlinux', '*.cpio', '*.cpio.gz', '*.img']) {
    assert.ok(ignoreLines.has(pattern), `.gitignore must exclude ${pattern}`);
  }

  const files = listTrackedOrRepoFiles(repoRoot);
  for (const rel of files) {
    assert.equal(
      isForbiddenGuestArtifactPath(rel),
      false,
      `Forbidden binary guest kernel/initramfs/disk artifact tracked in repository: ${rel}`
    );
  }

  // Negative checks proving the tracker gate catches regressions.
  assert.equal(isForbiddenGuestArtifactPath('fixtures/bzImage'), true);
  assert.equal(isForbiddenGuestArtifactPath('vmlinux'), true);
  assert.equal(isForbiddenGuestArtifactPath('out/initramfs.cpio'), true);
  assert.equal(isForbiddenGuestArtifactPath('out/initramfs.cpio.gz'), true);
  assert.equal(isForbiddenGuestArtifactPath('disks/rootfs.img'), true);
  assert.equal(isForbiddenGuestArtifactPath('crates/romi-hv/src/kvm.rs'), false);
});

