export {
  FONT_STACKS,
  HEART_PALETTES,
  SPACING_TOKENS,
  THEME_PALETTES,
  TYPE_TOKENS,
  type DensityMode,
  type HeartVariant,
  type HeartVariantPalette,
  type ThemeMode,
  type ThemePalette,
} from '../generated/tokens';

import { THEME_PALETTES, type ThemeMode } from '../generated/tokens';

export interface ContrastCheckRow {
  pair: string;
  fg: string;
  bg: string;
  ratio: number;
  required: number;
  standard: 'WCAG AA Text (4.5:1)' | 'WCAG 1.4.11 Non-Text (3.0:1)';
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
  const pairs: Array<{
    pair: string;
    fg: string;
    bg: string;
    required: number;
    standard: ContrastCheckRow['standard'];
  }> = [
    { pair: 'Primary text on surface', fg: t.textPrimary, bg: t.bgSurface, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Primary text on canvas', fg: t.textPrimary, bg: t.bgCanvas, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Secondary text on surface', fg: t.textSecondary, bg: t.bgSurface, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Muted text on surface', fg: t.textMuted, bg: t.bgSurface, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Primary text on selected row', fg: t.textPrimary, bg: t.bgSelected, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Accent button text on accent', fg: t.accentText, bg: t.accent, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Status Done on surface', fg: t.statusDone, bg: t.bgSurface, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Status Progress on surface', fg: t.statusProgress, bg: t.bgSurface, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Status Blocked on surface', fg: t.statusBlocked, bg: t.bgSurface, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
    { pair: 'Control border on surface', fg: t.controlBorder, bg: t.bgSurface, required: 3.0, standard: 'WCAG 1.4.11 Non-Text (3.0:1)' },
    { pair: 'Control border on canvas', fg: t.controlBorder, bg: t.bgCanvas, required: 3.0, standard: 'WCAG 1.4.11 Non-Text (3.0:1)' },
    { pair: 'Console text on consoleBg', fg: t.consoleText, bg: t.consoleBg, required: 4.5, standard: 'WCAG AA Text (4.5:1)' },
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
