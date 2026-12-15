/**
 * LiveHub design tokens shared by Web, Tauri and Expo.
 * Keep this package dependency-free so both Metro and Vite can consume it.
 */
export const colors = {
  dark: {
    background: "#0b0d10",
    backgroundElevated: "#12161b",
    panel: "#151a21",
    panelStrong: "#1a2028",
    border: "#2a3440",
    borderStrong: "#3a4655",
    text: "#e8edf3",
    textMuted: "#8f9bab",
    textFaint: "#667386",
    accent: "#7dd3fc",
    accentStrong: "#38bdf8",
    accentInk: "#06202b",
    danger: "#fda4af",
    dangerBackground: "#3b1219",
    success: "#86efac",
  },
  light: {
    background: "#f4f6f8",
    backgroundElevated: "#ffffff",
    panel: "#ffffff",
    panelStrong: "#f7f9fb",
    border: "#dbe2ea",
    borderStrong: "#c2ccd8",
    text: "#16202b",
    textMuted: "#5c6a7a",
    textFaint: "#8592a3",
    accent: "#0369a1",
    accentStrong: "#075985",
    accentInk: "#f0f9ff",
    danger: "#b91c1c",
    dangerBackground: "#fef2f2",
    success: "#15803d",
  },
} as const;

export const spacing = {
  xs: 4,
  sm: 8,
  md: 12,
  lg: 16,
  xl: 24,
  xxl: 32,
} as const;

export const radii = {
  sm: 9,
  md: 12,
  lg: 14,
  xl: 20,
  full: 9999,
} as const;

export const fontSizes = {
  xs: 11,
  sm: 12,
  md: 14,
  lg: 16,
  xl: 20,
  xxl: 26,
} as const;

export const fonts = {
  body: "System",
  heading: "System",
  mono: "monospace",
} as const;

export type ColorScheme = keyof typeof colors;
export type ThemeColors = (typeof colors)[ColorScheme];

export type PaletteName =
  | "nord"
  | "catppuccin"
  | "tokyo"
  | "solarized"
  | "rosepine"
  | "steampunk"
  | "dieselpunk"
  | "atompunk"
  | "cyberpunk"
  | "cassette-futurism"
  | "space-futurism"
  | "synthwave"
  | "vaporwave"
  | "y2k"
  | "frutiger-aero";

export type PaletteColors = {
  background: string;
  panel: string;
  panelStrong: string;
  border: string;
  borderStrong: string;
  text: string;
  textMuted: string;
  accent: string;
  accentInk: string;
  danger: string;
  dangerBackground: string;
  success: string;
};

export const palettes: Record<PaletteName, { dark: PaletteColors; light: PaletteColors }> = {
  nord: {
    dark: {
      background: "#2e3440",
      panel: "#3b4252",
      panelStrong: "#434c5e",
      border: "#4c566a",
      borderStrong: "#5e6a80",
      text: "#eceff4",
      textMuted: "#d8dee9",
      accent: "#88c0d0",
      accentInk: "#2e3440",
      danger: "#bf616a",
      dangerBackground: "#4a2b33",
      success: "#a3be8c",
    },
    light: {
      background: "#eceff4",
      panel: "#ffffff",
      panelStrong: "#e5e9f0",
      border: "#d8dee9",
      borderStrong: "#b8c2d1",
      text: "#2e3440",
      textMuted: "#4c566a",
      accent: "#5e81ac",
      accentInk: "#ffffff",
      danger: "#bf616a",
      dangerBackground: "#f8e8ea",
      success: "#6f8f5f",
    },
  },
  catppuccin: {
    dark: {
      background: "#1e1e2e",
      panel: "#181825",
      panelStrong: "#313244",
      border: "#45475a",
      borderStrong: "#585b70",
      text: "#cdd6f4",
      textMuted: "#a6adc8",
      accent: "#89b4fa",
      accentInk: "#11111b",
      danger: "#f38ba8",
      dangerBackground: "#3d2230",
      success: "#a6e3a1",
    },
    light: {
      background: "#eff1f5",
      panel: "#ffffff",
      panelStrong: "#e6e9ef",
      border: "#ccd0da",
      borderStrong: "#bcc0cc",
      text: "#4c4f69",
      textMuted: "#6c6f85",
      accent: "#1e66f5",
      accentInk: "#ffffff",
      danger: "#d20f39",
      dangerBackground: "#fce8eb",
      success: "#40a02b",
    },
  },
  tokyo: {
    dark: {
      background: "#1a1b26",
      panel: "#16161e",
      panelStrong: "#24283b",
      border: "#414868",
      borderStrong: "#565f89",
      text: "#c0caf5",
      textMuted: "#a9b1d6",
      accent: "#7aa2f7",
      accentInk: "#1a1b26",
      danger: "#f7768e",
      dangerBackground: "#3b2230",
      success: "#9ece6a",
    },
    light: {
      background: "#e1e2e7",
      panel: "#ffffff",
      panelStrong: "#d0d5e3",
      border: "#b8bfd4",
      borderStrong: "#9aa3bd",
      text: "#3760bf",
      textMuted: "#6172b0",
      accent: "#2e63d6",
      accentInk: "#ffffff",
      danger: "#d64f67",
      dangerBackground: "#f8e6ea",
      success: "#4f8f3a",
    },
  },
  solarized: {
    dark: {
      background: "#002b36",
      panel: "#073642",
      panelStrong: "#0b4451",
      border: "#586e75",
      borderStrong: "#657b83",
      text: "#eee8d5",
      textMuted: "#93a1a1",
      accent: "#b58900",
      accentInk: "#002b36",
      danger: "#dc322f",
      dangerBackground: "#4a2425",
      success: "#859900",
    },
    light: {
      background: "#fdf6e3",
      panel: "#fffaf0",
      panelStrong: "#eee8d5",
      border: "#d9d2bd",
      borderStrong: "#c2bca9",
      text: "#586e75",
      textMuted: "#657b83",
      accent: "#268bd2",
      accentInk: "#ffffff",
      danger: "#dc322f",
      dangerBackground: "#fbe8e5",
      success: "#859900",
    },
  },
  rosepine: {
    dark: {
      background: "#191724",
      panel: "#1f1d2e",
      panelStrong: "#26233a",
      border: "#524f67",
      borderStrong: "#6e6a86",
      text: "#e0def4",
      textMuted: "#908caa",
      accent: "#c4a7e7",
      accentInk: "#191724",
      danger: "#eb6f92",
      dangerBackground: "#3b2130",
      success: "#9ccfd8",
    },
    light: {
      background: "#faf4ed",
      panel: "#fffaf3",
      panelStrong: "#f2e9e1",
      border: "#e5ded6",
      borderStrong: "#cfc5bc",
      text: "#575279",
      textMuted: "#797593",
      accent: "#907aa9",
      accentInk: "#ffffff",
      danger: "#b4637a",
      dangerBackground: "#fae9ed",
      success: "#56949f",
    },
  },
  steampunk: {
    dark: {
      background: "#1b120c",
      panel: "#261a12",
      panelStrong: "#332217",
      border: "#5a3b26",
      borderStrong: "#7a5133",
      text: "#f3e4c7",
      textMuted: "#c9b18b",
      accent: "#d79a45",
      accentInk: "#1b120c",
      danger: "#e06b5a",
      dangerBackground: "#3d1e1a",
      success: "#a9b56a",
    },
    light: {
      background: "#f4ead7",
      panel: "#fff8e8",
      panelStrong: "#e7d6b8",
      border: "#cdb891",
      borderStrong: "#ad956b",
      text: "#332014",
      textMuted: "#6e5437",
      accent: "#9a5a1f",
      accentInk: "#fff8e8",
      danger: "#a23b32",
      dangerBackground: "#f8e1db",
      success: "#687a35",
    },
  },
  dieselpunk: {
    dark: {
      background: "#151a16",
      panel: "#1f261f",
      panelStrong: "#2c352b",
      border: "#4a5343",
      borderStrong: "#68735d",
      text: "#dce3cf",
      textMuted: "#aeb8a0",
      accent: "#c97b3f",
      accentInk: "#151a16",
      danger: "#e06a55",
      dangerBackground: "#3c1e1a",
      success: "#95a76b",
    },
    light: {
      background: "#e8e4d5",
      panel: "#f7f3e4",
      panelStrong: "#d7d2be",
      border: "#bdb7a0",
      borderStrong: "#9a957f",
      text: "#20251d",
      textMuted: "#565e4c",
      accent: "#8b4a25",
      accentInk: "#fff8e8",
      danger: "#9c2f2f",
      dangerBackground: "#f5ded8",
      success: "#576b39",
    },
  },
  atompunk: {
    dark: {
      background: "#0e1c1d",
      panel: "#132a2b",
      panelStrong: "#1b393a",
      border: "#2d5b5a",
      borderStrong: "#3f7a76",
      text: "#e9f4e9",
      textMuted: "#a7c6bd",
      accent: "#f2a65a",
      accentInk: "#122022",
      danger: "#e85f5c",
      dangerBackground: "#3b1c1a",
      success: "#65d6a6",
    },
    light: {
      background: "#eef4e8",
      panel: "#fbfff4",
      panelStrong: "#dbe7d0",
      border: "#b9cbb0",
      borderStrong: "#95ab8d",
      text: "#17352f",
      textMuted: "#4c6a5f",
      accent: "#b84a1f",
      accentInk: "#fffaf0",
      danger: "#b23b3b",
      dangerBackground: "#f7dfd9",
      success: "#2f7b5c",
    },
  },
  cyberpunk: {
    dark: {
      background: "#0a0712",
      panel: "#120a1f",
      panelStrong: "#1c1030",
      border: "#3b2258",
      borderStrong: "#5a2f82",
      text: "#f2e9ff",
      textMuted: "#b9a6d8",
      accent: "#ff2e97",
      accentInk: "#140819",
      danger: "#ff5c7a",
      dangerBackground: "#3c1023",
      success: "#35f2c4",
    },
    light: {
      background: "#f2e9f8",
      panel: "#fff7ff",
      panelStrong: "#e7d8f1",
      border: "#cdb4e0",
      borderStrong: "#a984c4",
      text: "#241033",
      textMuted: "#664b7c",
      accent: "#b9007a",
      accentInk: "#ffffff",
      danger: "#b3003c",
      dangerBackground: "#f8dce5",
      success: "#007d6b",
    },
  },
  "cassette-futurism": {
    dark: {
      background: "#181614",
      panel: "#22201c",
      panelStrong: "#2d2a24",
      border: "#4a463c",
      borderStrong: "#676154",
      text: "#efe7d4",
      textMuted: "#b9af9a",
      accent: "#e38b3a",
      accentInk: "#1b1712",
      danger: "#d36055",
      dangerBackground: "#3a1f1b",
      success: "#9fb36a",
    },
    light: {
      background: "#e9e2d2",
      panel: "#f8f2e4",
      panelStrong: "#d9cfbb",
      border: "#c1b59e",
      borderStrong: "#a3977e",
      text: "#25221c",
      textMuted: "#5d5648",
      accent: "#a85b1f",
      accentInk: "#fff9ec",
      danger: "#9a3d32",
      dangerBackground: "#f5e0d8",
      success: "#5d6f35",
    },
  },
  "space-futurism": {
    dark: {
      background: "#081018",
      panel: "#101c29",
      panelStrong: "#172838",
      border: "#2b455c",
      borderStrong: "#3c5f7a",
      text: "#e7f1fb",
      textMuted: "#a7bbcf",
      accent: "#f5a623",
      accentInk: "#0c1620",
      danger: "#e85d5a",
      dangerBackground: "#3b1c1c",
      success: "#5bd6a2",
    },
    light: {
      background: "#eef3f8",
      panel: "#faffff",
      panelStrong: "#dce7f1",
      border: "#b9cadb",
      borderStrong: "#93a9be",
      text: "#122536",
      textMuted: "#4d6478",
      accent: "#0b5da8",
      accentInk: "#ffffff",
      danger: "#b23b3b",
      dangerBackground: "#f7dedb",
      success: "#1f7b5c",
    },
  },
  synthwave: {
    dark: {
      background: "#0b0518",
      panel: "#170a2a",
      panelStrong: "#24103f",
      border: "#4a2467",
      borderStrong: "#6e3694",
      text: "#ffe9ff",
      textMuted: "#c9a7da",
      accent: "#ff4fb3",
      accentInk: "#180620",
      danger: "#ff5f7a",
      dangerBackground: "#3d1027",
      success: "#53e0ff",
    },
    light: {
      background: "#f7e9f8",
      panel: "#fff6ff",
      panelStrong: "#eed6f1",
      border: "#d8b4e2",
      borderStrong: "#b68ac8",
      text: "#2a1437",
      textMuted: "#6c4d7d",
      accent: "#c10086",
      accentInk: "#ffffff",
      danger: "#b0004c",
      dangerBackground: "#f8dce7",
      success: "#007f8f",
    },
  },
  vaporwave: {
    dark: {
      background: "#1c1730",
      panel: "#27213d",
      panelStrong: "#332b50",
      border: "#564b78",
      borderStrong: "#7466a0",
      text: "#f5eaff",
      textMuted: "#c2b2df",
      accent: "#ff86c8",
      accentInk: "#24162d",
      danger: "#ff6f91",
      dangerBackground: "#3e1b2d",
      success: "#67d7cf",
    },
    light: {
      background: "#f6eef7",
      panel: "#fff8ff",
      panelStrong: "#ead9ee",
      border: "#d6bfe0",
      borderStrong: "#b69cbf",
      text: "#2b1d39",
      textMuted: "#6b547a",
      accent: "#b03a9a",
      accentInk: "#ffffff",
      danger: "#ad2f61",
      dangerBackground: "#f7dde6",
      success: "#1c807b",
    },
  },
  y2k: {
    dark: {
      background: "#0b1218",
      panel: "#121c24",
      panelStrong: "#1b2a35",
      border: "#33495a",
      borderStrong: "#496579",
      text: "#e5f4ff",
      textMuted: "#a5becf",
      accent: "#42b6e8",
      accentInk: "#06131c",
      danger: "#ff5d7b",
      dangerBackground: "#3d1824",
      success: "#5ee0b0",
    },
    light: {
      background: "#e8f0f6",
      panel: "#ffffff",
      panelStrong: "#d9e6ee",
      border: "#b9cedb",
      borderStrong: "#96b1c3",
      text: "#0f2634",
      textMuted: "#4b6879",
      accent: "#0b6fa8",
      accentInk: "#ffffff",
      danger: "#b3314d",
      dangerBackground: "#f7dfe7",
      success: "#137a64",
    },
  },
  "frutiger-aero": {
    dark: {
      background: "#0d1d22",
      panel: "#132a30",
      panelStrong: "#1b3940",
      border: "#31525a",
      borderStrong: "#48727b",
      text: "#e6f5f2",
      textMuted: "#a7c9c7",
      accent: "#42c7b7",
      accentInk: "#07201f",
      danger: "#ef6f6a",
      dangerBackground: "#3d1d1c",
      success: "#9be56f",
    },
    light: {
      background: "#e8f5f3",
      panel: "#fbfffd",
      panelStrong: "#d7ece8",
      border: "#b2d4cc",
      borderStrong: "#8bbbb2",
      text: "#11342f",
      textMuted: "#4b6f68",
      accent: "#007f8f",
      accentInk: "#f0ffff",
      danger: "#b23b45",
      dangerBackground: "#f9dfe2",
      success: "#1f7d3f",
    },
  },
};

/**
 * Semantic color layer.
 *
 * Pages and components should consume these names instead of raw palette
 * values. A palette or theme change only remaps this layer.
 */
export type SemanticColors = {
  canvas: string;
  surface: string;
  surfaceRaised: string;
  surfaceMuted: string;
  border: string;
  borderStrong: string;
  text: string;
  textMuted: string;
  textFaint: string;
  accent: string;
  accentStrong: string;
  accentInk: string;
  danger: string;
  dangerSurface: string;
  success: string;
  overlay: string;
};

function semanticFromBase(base: {
  background: string;
  backgroundElevated: string;
  panel: string;
  panelStrong: string;
  border: string;
  borderStrong: string;
  text: string;
  textMuted: string;
  textFaint: string;
  accent: string;
  accentStrong: string;
  accentInk: string;
  danger: string;
  dangerBackground: string;
  success: string;
}): SemanticColors {
  return {
    canvas: base.background,
    surface: base.panel,
    surfaceRaised: base.backgroundElevated,
    surfaceMuted: base.panelStrong,
    border: base.border,
    borderStrong: base.borderStrong,
    text: base.text,
    textMuted: base.textMuted,
    textFaint: base.textFaint,
    accent: base.accent,
    accentStrong: base.accentStrong,
    accentInk: base.accentInk,
    danger: base.danger,
    dangerSurface: base.dangerBackground,
    success: base.success,
    overlay: "rgb(0 0 0 / 55%)",
  };
}

function semanticFromPalette(base: PaletteColors): SemanticColors {
  return {
    canvas: base.background,
    surface: base.panel,
    surfaceRaised: base.panelStrong,
    surfaceMuted: base.panelStrong,
    border: base.border,
    borderStrong: base.borderStrong,
    text: base.text,
    textMuted: base.textMuted,
    textFaint: base.textMuted,
    accent: base.accent,
    accentStrong: base.accent,
    accentInk: base.accentInk,
    danger: base.danger,
    dangerSurface: base.dangerBackground,
    success: base.success,
    overlay: "rgb(0 0 0 / 55%)",
  };
}

export const semanticColors = {
  light: semanticFromBase(colors.light),
  dark: semanticFromBase(colors.dark),
} as const;

export const semanticPalettes: Record<string, SemanticColors> = Object.fromEntries(
  Object.entries(palettes).flatMap(([name, variants]) => [
    [`${name}_light`, semanticFromPalette(variants.light)],
    [`${name}_dark`, semanticFromPalette(variants.dark)],
  ]),
);

export const typography = {
  display: { fontSize: 26, lineHeight: 1.2, fontWeight: 700 },
  title: { fontSize: 20, lineHeight: 1.3, fontWeight: 650 },
  subtitle: { fontSize: 16, lineHeight: 1.4, fontWeight: 600 },
  body: { fontSize: 14, lineHeight: 1.6, fontWeight: 400 },
  small: { fontSize: 12, lineHeight: 1.5, fontWeight: 400 },
  caption: { fontSize: 11, lineHeight: 1.4, fontWeight: 500 },
  mono: { fontSize: 12, lineHeight: 1.5, fontWeight: 400 },
} as const;

export const fontWeights = {
  regular: 400,
  medium: 500,
  semibold: 600,
  bold: 700,
} as const;

export const shadows = {
  none: "none",
  raised: "0 8px 24px rgb(20 44 78 / 8%)",
  overlay: "0 18px 50px rgb(20 44 78 / 14%)",
  modal: "0 24px 70px rgb(0 0 0 / 32%)",
} as const;

export const motion = {
  fast: { duration: 120, easing: "cubic-bezier(.2,.8,.2,1)" },
  normal: { duration: 180, easing: "cubic-bezier(.2,.8,.2,1)" },
  slow: { duration: 260, easing: "cubic-bezier(.2,.8,.2,1)" },
  reduced: { duration: 0, easing: "linear" },
} as const;

export const zIndex = {
  base: 0,
  dropdown: 20,
  sticky: 30,
  overlay: 40,
  modal: 50,
  toast: 60,
} as const;

export const breakpoints = {
  mobile: 640,
  tablet: 900,
  desktop: 1200,
  wide: 1440,
} as const;

export const iconSizes = {
  sm: 14,
  md: 16,
  lg: 20,
} as const;

export const density = {
  comfortable: { controlHeight: 36, rowHeight: 40, gap: 12 },
  compact: { controlHeight: 30, rowHeight: 32, gap: 8 },
} as const;

/**
 * Produce the CSS custom properties consumed by the web shell. Keeping this
 * function in tokens prevents a second hand-maintained color table.
 */
export function semanticCssVariables(colors: SemanticColors): Record<string, string> {
  return {
    "--lh-color-canvas": colors.canvas,
    "--lh-color-surface": colors.surface,
    "--lh-color-surface-raised": colors.surfaceRaised,
    "--lh-color-surface-muted": colors.surfaceMuted,
    "--lh-color-border": colors.border,
    "--lh-color-border-strong": colors.borderStrong,
    "--lh-color-text": colors.text,
    "--lh-color-text-muted": colors.textMuted,
    "--lh-color-text-faint": colors.textFaint,
    "--lh-color-accent": colors.accent,
    "--lh-color-accent-strong": colors.accentStrong,
    "--lh-color-accent-ink": colors.accentInk,
    "--lh-color-danger": colors.danger,
    "--lh-color-danger-surface": colors.dangerSurface,
    "--lh-color-success": colors.success,
    "--lh-color-overlay": colors.overlay,
    "--lh-shadow-raised": shadows.raised,
    "--lh-shadow-overlay": shadows.overlay,
    "--lh-shadow-modal": shadows.modal,
  };
}
