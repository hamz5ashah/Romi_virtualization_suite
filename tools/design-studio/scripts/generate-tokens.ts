import fs from 'node:fs';
import path from 'node:path';

const repoRoot = path.resolve(import.meta.dirname, '../../..');
const tokensPath = path.join(repoRoot, 'docs/design/tokens.json');
const outDir = path.join(repoRoot, 'tools/design-studio/src/generated');

const raw = fs.readFileSync(tokensPath, 'utf8');
const tokens = JSON.parse(raw);

fs.mkdirSync(outDir, { recursive: true });

function themeVars(t: Record<string, string>): string {
  return [
    `  --romi-bg-canvas: ${t.bgCanvas};`,
    `  --romi-bg-surface: ${t.bgSurface};`,
    `  --romi-bg-subtle: ${t.bgSubtle};`,
    `  --romi-bg-elevated: ${t.bgElevated};`,
    `  --romi-bg-selected: ${t.bgSelected};`,
    `  --romi-bg-hover: ${t.bgHover};`,
    `  --romi-scrim: ${t.scrim};`,
    `  --romi-border: ${t.border};`,
    `  --romi-control-border: ${t.controlBorder};`,
    `  --romi-border-strong: ${t.borderStrong};`,
    `  --romi-border-focus: ${t.borderFocus};`,
    `  --romi-text-primary: ${t.textPrimary};`,
    `  --romi-text-secondary: ${t.textSecondary};`,
    `  --romi-text-muted: ${t.textMuted};`,
    `  --romi-accent: ${t.accent};`,
    `  --romi-accent-hover: ${t.accentHover};`,
    `  --romi-accent-text: ${t.accentText};`,
    `  --romi-accent-subtle-text: ${t.accentSubtleText};`,
    `  --romi-status-done: ${t.statusDone};`,
    `  --romi-status-progress: ${t.statusProgress};`,
    `  --romi-status-blocked: ${t.statusBlocked};`,
    `  --romi-status-planned: ${t.statusPlanned};`,
    `  --romi-console-bg: ${t.consoleBg};`,
    `  --romi-console-text: ${t.consoleText};`,
    `  --romi-console-muted: ${t.consoleMuted};`,
    `  --romi-console-accent: ${t.consoleAccent};`,
  ].join('\n');
}

const cssContent = `/* AUTO-GENERATED from docs/design/tokens.json — do not edit by hand. Run: npm run generate:tokens */

:root {
${themeVars(tokens.themes.light)}
  --romi-control-h: ${tokens.controlHeight.comfortable};
  --romi-row-py: ${tokens.rowPaddingY.comfortable};
  --romi-radius-sm: ${tokens.radius.sm};
  --romi-radius: ${tokens.radius.md};
  --romi-radius-lg: ${tokens.radius.lg};
  --romi-motion-fast: ${tokens.motion.fast};
  --romi-motion-standard: ${tokens.motion.standard};
  --romi-font-ui: ${tokens.typography.uiFamily};
  --romi-font-mono: ${tokens.typography.monoFamily};
}

.dark {
${themeVars(tokens.themes.dark)}
}

.high-contrast {
${themeVars(tokens.themes['high-contrast'])}
}

.density-compact {
  --romi-control-h: ${tokens.controlHeight.compact};
  --romi-row-py: ${tokens.rowPaddingY.compact};
}
`;

const spacingArray = Object.entries(tokens.spacing).map(([key, val]) => {
  const entry = val as { px: number; role: string };
  return { token: `space-${key}`, px: entry.px, role: entry.role };
});

const tsContent = `/* AUTO-GENERATED from docs/design/tokens.json — do not edit by hand. Run: npm run generate:tokens */

export type ThemeMode = 'light' | 'dark' | 'high-contrast';
export type DensityMode = 'comfortable' | 'compact';
export type HeartVariant = 'color-light' | 'color-dark' | 'mono-light' | 'mono-dark';

export interface ThemePalette {
  name: string;
  bgCanvas: string;
  bgSurface: string;
  bgSubtle: string;
  bgElevated: string;
  bgSelected: string;
  bgHover: string;
  scrim: string;
  border: string;
  controlBorder: string;
  borderStrong: string;
  borderFocus: string;
  textPrimary: string;
  textSecondary: string;
  textMuted: string;
  accent: string;
  accentHover: string;
  accentText: string;
  accentSubtleText: string;
  statusDone: string;
  statusProgress: string;
  statusBlocked: string;
  statusPlanned: string;
  consoleBg: string;
  consoleText: string;
  consoleMuted: string;
  consoleAccent: string;
}

export interface HeartVariantPalette {
  label: string;
  surfaceBg: string;
  surfaceBorder: string;
  surfaceText: string;
  bodyFill: string;
  chamberFill: string;
  vesselStroke: string;
  outline: string;
  coronary: string;
}

export const FONT_STACKS = ${JSON.stringify(
  {
    ui: tokens.typography.uiFamily,
    mono: tokens.typography.monoFamily,
  },
  null,
  2
)} as const;

export const THEME_PALETTES: Record<ThemeMode, ThemePalette> = ${JSON.stringify(tokens.themes, null, 2)};

export const HEART_PALETTES: Record<HeartVariant, HeartVariantPalette> = ${JSON.stringify(tokens.brandHeart, null, 2)};

export const SPACING_TOKENS: Array<{ token: string; px: number; role: string }> = ${JSON.stringify(spacingArray, null, 2)};

export const TYPE_TOKENS: Array<{ token: string; size: string; weight: string; role: string }> = ${JSON.stringify(tokens.typography.scale, null, 2)};
`;

fs.writeFileSync(path.join(outDir, 'tokens.css'), cssContent, 'utf8');
fs.writeFileSync(path.join(outDir, 'tokens.ts'), tsContent, 'utf8');

console.log('Generated tools/design-studio/src/generated/tokens.css and tokens.ts from docs/design/tokens.json');
