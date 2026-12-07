export type ThemeMode = 'light' | 'dark' | 'high-contrast';
export type DensityMode = 'comfortable' | 'compact';

export interface ThemePalette {
  name: string;
  bgCanvas: string;
  bgSurface: string;
  bgSubtle: string;
  bgSelected: string;
  border: string;
  borderStrong: string;
  textPrimary: string;
  textSecondary: string;
  textMuted: string;
  accent: string;
  accentText: string;
  statusDone: string;
  statusProgress: string;
  statusBlocked: string;
  statusPlanned: string;
}

export const THEME_PALETTES: Record<ThemeMode, ThemePalette> = {
  light: {
    name: 'Light',
    bgCanvas: '#F3F3F4',
    bgSurface: '#FFFFFF',
    bgSubtle: '#EBECEE',
    bgSelected: '#F7E9EC',
    border: '#D4D5D8',
    borderStrong: '#B0B3B8',
    textPrimary: '#16171A',
    textSecondary: '#4A4D54',
    textMuted: '#5C6068',
    accent: '#A31B2E',
    accentText: '#FFFFFF',
    statusDone: '#186A3B',
    statusProgress: '#9A5B00',
    statusBlocked: '#A31B2E',
    statusPlanned: '#4A4D54',
  },
  dark: {
    name: 'Dark',
    bgCanvas: '#161719',
    bgSurface: '#1E1F22',
    bgSubtle: '#25272B',
    bgSelected: '#382026',
    border: '#33363C',
    borderStrong: '#4D515A',
    textPrimary: '#EBEBEE',
    textSecondary: '#B4B7BF',
    textMuted: '#989CA6',
    accent: '#C92A3F',
    accentText: '#FFFFFF',
    statusDone: '#4ADE80',
    statusProgress: '#FBBF24',
    statusBlocked: '#F87171',
    statusPlanned: '#A3A7B0',
  },
  'high-contrast': {
    name: 'High contrast',
    bgCanvas: '#000000',
    bgSurface: '#0A0A0A',
    bgSubtle: '#141414',
    bgSelected: '#3D0912',
    border: '#FFFFFF',
    borderStrong: '#FFFFFF',
    textPrimary: '#FFFFFF',
    textSecondary: '#F0F0F0',
    textMuted: '#D9D9D9',
    accent: '#FF4D63',
    accentText: '#000000',
    statusDone: '#66FF99',
    statusProgress: '#FFEB3B',
    statusBlocked: '#FF6B7D',
    statusPlanned: '#FFFFFF',
  },
};

export interface ContrastCheckRow {
  pair: string;
  fg: string;
  bg: string;
  ratio: number;
  required: number;
  passes: boolean;
}

function hexToRgb(hex: string): [number, number, number] {
  const clean = hex.replace('#', '').trim();
  if (clean.length !== 6) {
    throw new Error(`Invalid hex color: ${hex}`);
  }
  const num = parseInt(clean, 16);
  return [(num >> 16) & 255, (num >> 8) & 255, num & 255];
}

export function getRelativeLuminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex).map((c) => {
    const srgb = c / 255;
    return srgb <= 0.03928 ? srgb / 12.92 : Math.pow((srgb + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function getContrastRatio(fgHex: string, bgHex: string): number {
  const l1 = getRelativeLuminance(fgHex);
  const l2 = getRelativeLuminance(bgHex);
  const lighter = Math.max(l1, l2);
  const darker = Math.min(l1, l2);
  return Number(((lighter + 0.05) / (darker + 0.05)).toFixed(2));
}

export function meetsWcagAA(fgHex: string, bgHex: string, required = 4.5): boolean {
  return getContrastRatio(fgHex, bgHex) >= required;
}

export function auditThemeContrast(mode: ThemeMode): ContrastCheckRow[] {
  const t = THEME_PALETTES[mode];
  const pairs: Array<{ pair: string; fg: string; bg: string; required: number }> = [
    { pair: 'Primary text on surface', fg: t.textPrimary, bg: t.bgSurface, required: 4.5 },
    { pair: 'Primary text on canvas', fg: t.textPrimary, bg: t.bgCanvas, required: 4.5 },
    { pair: 'Secondary text on surface', fg: t.textSecondary, bg: t.bgSurface, required: 4.5 },
    { pair: 'Muted text on surface', fg: t.textMuted, bg: t.bgSurface, required: 4.5 },
    { pair: 'Primary text on selected row', fg: t.textPrimary, bg: t.bgSelected, required: 4.5 },
    { pair: 'Accent button text on accent', fg: t.accentText, bg: t.accent, required: 4.5 },
    { pair: 'Status Done on surface', fg: t.statusDone, bg: t.bgSurface, required: 4.5 },
    { pair: 'Status Progress on surface', fg: t.statusProgress, bg: t.bgSurface, required: 4.5 },
    { pair: 'Status Blocked on surface', fg: t.statusBlocked, bg: t.bgSurface, required: 4.5 },
  ];

  return pairs.map((p) => {
    const ratio = getContrastRatio(p.fg, p.bg);
    return {
      ...p,
      ratio,
      passes: ratio >= p.required,
    };
  });
}

export const SPACING_TOKENS = [
  { token: 'space-1', px: 4, role: 'Inline icon gap, hairline padding' },
  { token: 'space-2', px: 8, role: 'Toolbar gaps, compact control inset' },
  { token: 'space-3', px: 12, role: 'Panel padding, table cell horizontal inset' },
  { token: 'space-4', px: 16, role: 'Section padding, dialog interior margin' },
  { token: 'space-6', px: 24, role: 'Major pane separation' },
  { token: 'space-8', px: 32, role: 'Dialog outer breathing room' },
];

export const TYPE_TOKENS = [
  { token: 'type-secondary', size: '11px', weight: '400', role: 'Status bar, field hints, table headers' },
  { token: 'type-body-compact', size: '12px', weight: '400', role: 'Compact density rows, tree labels' },
  { token: 'type-body', size: '13px', weight: '400', role: 'Default UI body copy, form labels' },
  { token: 'type-section', size: '14px', weight: '600', role: 'Section headings (no display-size type)' },
  { token: 'type-mono', size: '12px', weight: '400', role: 'Serial console, logs, paths, tabular metrics' },
];
