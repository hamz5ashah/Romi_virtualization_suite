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
  STATUS_ITEMS,
  WIREFRAME_SPECS,
  countApprovedWireframes,
  countByStatus,
  filterStatusItems,
} from './status';

test('all Light, Dark, and High-Contrast theme token pairs pass WCAG AA (>= 4.5:1)', () => {
  const themes: ThemeMode[] = ['light', 'dark', 'high-contrast'];
  for (const mode of themes) {
    const rows = auditThemeContrast(mode);
    assert.ok(rows.length >= 9, `Expected >= 9 pairs for ${mode}`);
    for (const row of rows) {
      assert.equal(
        row.passes,
        true,
        `${mode} failed contrast on "${row.pair}": ${row.fg} on ${row.bg} = ${row.ratio}:1 (need >= ${row.required}:1)`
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

test('M0 status ledger honestly distinguishes Done (tested) from Blocked items', () => {
  const m0Items = filterStatusItems(STATUS_ITEMS, {
    milestone: 'M0',
    status: 'ALL',
    query: '',
  });
  const counts = countByStatus(m0Items);
  assert.equal(counts['Done (tested)'], 7);
  assert.equal(counts.Blocked, 3);
  assert.equal(counts['In progress'], 0);

  const kvmMatches = filterStatusItems(STATUS_ITEMS, {
    milestone: 'ALL',
    status: 'Blocked',
    query: 'kvm',
  });
  assert.equal(kvmMatches.length, 1);
  assert.equal(kvmMatches[0].id, 'M0-09');
});

test('wireframe approval counter tracks all 8 Section 10 wireframes accurately', () => {
  assert.equal(WIREFRAME_SPECS.length, 8);
  const initial = countApprovedWireframes({});
  assert.deepEqual(initial, { approved: 0, revision: 0, pending: 8, total: 8 });

  const updated = countApprovedWireframes({
    'main-window': { state: 'approved', note: 'Matches dense layout' },
    about: { state: 'approved', note: 'Exact Section 4 copy' },
    console: { state: 'revision', note: 'Add Right-Ctrl note' },
  });
  assert.deepEqual(updated, { approved: 2, revision: 1, pending: 5, total: 8 });
});
