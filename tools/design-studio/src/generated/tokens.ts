/* AUTO-GENERATED from docs/design/tokens.json — do not edit by hand. Run: npm run generate:tokens */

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

export const FONT_STACKS = {
  "ui": "\"Segoe UI Variable Text\", \"Segoe UI\", system-ui, -apple-system, \"Noto Sans\", \"Ubuntu\", \"Cantarell\", \"DejaVu Sans\", sans-serif",
  "mono": "\"Cascadia Mono\", \"DejaVu Sans Mono\", \"Liberation Mono\", ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
} as const;

export const THEME_PALETTES: Record<ThemeMode, ThemePalette> = {
  "light": {
    "name": "Light",
    "bgCanvas": "#F3F3F4",
    "bgSurface": "#FFFFFF",
    "bgSubtle": "#EBECEE",
    "bgElevated": "#FFFFFF",
    "bgSelected": "#F7E9EC",
    "bgHover": "#E5E6E8",
    "scrim": "rgba(0, 0, 0, 0.45)",
    "border": "#D4D5D8",
    "controlBorder": "#767980",
    "borderStrong": "#767980",
    "borderFocus": "#A31B2E",
    "textPrimary": "#16171A",
    "textSecondary": "#4A4D54",
    "textMuted": "#5C6068",
    "accent": "#A31B2E",
    "accentHover": "#881525",
    "accentText": "#FFFFFF",
    "accentSubtleText": "#8C1727",
    "statusDone": "#186A3B",
    "statusProgress": "#9A5B00",
    "statusBlocked": "#A31B2E",
    "statusPlanned": "#4A4D54",
    "consoleBg": "#101214",
    "consoleText": "#E5E7EB",
    "consoleMuted": "#9FA6B2",
    "consoleAccent": "#7CE0A0"
  },
  "dark": {
    "name": "Dark",
    "bgCanvas": "#161719",
    "bgSurface": "#1E1F22",
    "bgSubtle": "#25272B",
    "bgElevated": "#2A2C31",
    "bgSelected": "#382026",
    "bgHover": "#2C2E33",
    "scrim": "rgba(0, 0, 0, 0.55)",
    "border": "#33363C",
    "controlBorder": "#6E727C",
    "borderStrong": "#6E727C",
    "borderFocus": "#E0485B",
    "textPrimary": "#EBEBEE",
    "textSecondary": "#B4B7BF",
    "textMuted": "#989CA6",
    "accent": "#C92A3F",
    "accentHover": "#DD394E",
    "accentText": "#FFFFFF",
    "accentSubtleText": "#F28B97",
    "statusDone": "#4ADE80",
    "statusProgress": "#FBBF24",
    "statusBlocked": "#F87171",
    "statusPlanned": "#A3A7B0",
    "consoleBg": "#0E1012",
    "consoleText": "#E5E7EB",
    "consoleMuted": "#9FA6B2",
    "consoleAccent": "#7CE0A0"
  },
  "high-contrast": {
    "name": "High contrast",
    "bgCanvas": "#000000",
    "bgSurface": "#0A0A0A",
    "bgSubtle": "#141414",
    "bgElevated": "#141414",
    "bgSelected": "#3D0912",
    "bgHover": "#222222",
    "scrim": "rgba(0, 0, 0, 0.75)",
    "border": "#FFFFFF",
    "controlBorder": "#FFFFFF",
    "borderStrong": "#FFFFFF",
    "borderFocus": "#FFEB3B",
    "textPrimary": "#FFFFFF",
    "textSecondary": "#F0F0F0",
    "textMuted": "#D9D9D9",
    "accent": "#FF4D63",
    "accentHover": "#FF7082",
    "accentText": "#000000",
    "accentSubtleText": "#FF94A2",
    "statusDone": "#66FF99",
    "statusProgress": "#FFEB3B",
    "statusBlocked": "#FF6B7D",
    "statusPlanned": "#FFFFFF",
    "consoleBg": "#000000",
    "consoleText": "#FFFFFF",
    "consoleMuted": "#D9D9D9",
    "consoleAccent": "#66FF99"
  }
};

export const HEART_PALETTES: Record<HeartVariant, HeartVariantPalette> = {
  "color-light": {
    "label": "Color · Light",
    "surfaceBg": "#FFFFFF",
    "surfaceBorder": "#D4D5D8",
    "surfaceText": "#16171A",
    "bodyFill": "#A31B2E",
    "chamberFill": "#7D1221",
    "vesselStroke": "#5F1520",
    "outline": "#4A0D16",
    "coronary": "#F3D1D6"
  },
  "color-dark": {
    "label": "Color · Dark",
    "surfaceBg": "#1E1F22",
    "surfaceBorder": "#33363C",
    "surfaceText": "#EBEBEE",
    "bodyFill": "#C92A3F",
    "chamberFill": "#9B1A2C",
    "vesselStroke": "#E86C7B",
    "outline": "#F4A0AA",
    "coronary": "#FAD9DE"
  },
  "mono-light": {
    "label": "Monochrome · Light",
    "surfaceBg": "#FFFFFF",
    "surfaceBorder": "#D4D5D8",
    "surfaceText": "#16171A",
    "bodyFill": "#1E1F22",
    "chamberFill": "#3B3E45",
    "vesselStroke": "#1E1F22",
    "outline": "#16171A",
    "coronary": "#FFFFFF"
  },
  "mono-dark": {
    "label": "Monochrome · Dark",
    "surfaceBg": "#1E1F22",
    "surfaceBorder": "#33363C",
    "surfaceText": "#EBEBEE",
    "bodyFill": "#E5E6EA",
    "chamberFill": "#B9BDC6",
    "vesselStroke": "#E5E6EA",
    "outline": "#FFFFFF",
    "coronary": "#161719"
  }
};

export const SPACING_TOKENS: Array<{ token: string; px: number; role: string }> = [
  {
    "token": "space-1",
    "px": 4,
    "role": "Inline icon gap, hairline padding"
  },
  {
    "token": "space-2",
    "px": 8,
    "role": "Toolbar gaps, compact control inset"
  },
  {
    "token": "space-3",
    "px": 12,
    "role": "Panel padding, table cell horizontal inset"
  },
  {
    "token": "space-4",
    "px": 16,
    "role": "Section padding, dialog interior margin"
  },
  {
    "token": "space-6",
    "px": 24,
    "role": "Major pane separation"
  },
  {
    "token": "space-8",
    "px": 32,
    "role": "Dialog outer breathing room"
  }
];

export const TYPE_TOKENS: Array<{ token: string; size: string; weight: string; role: string }> = [
  {
    "token": "type-secondary",
    "size": "11px",
    "weight": "400",
    "role": "Status bar, field hints, table headers"
  },
  {
    "token": "type-body-compact",
    "size": "12px",
    "weight": "400",
    "role": "Compact density rows, tree labels"
  },
  {
    "token": "type-body",
    "size": "13px",
    "weight": "400",
    "role": "Default UI body copy, form labels"
  },
  {
    "token": "type-section",
    "size": "14px",
    "weight": "600",
    "role": "Section headings (no display-size type)"
  },
  {
    "token": "type-mono",
    "size": "12px",
    "weight": "400",
    "role": "Serial console, logs, paths, tabular metrics"
  }
];
