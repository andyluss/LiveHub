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

export type PaletteName = "nord" | "catppuccin" | "tokyo" | "solarized" | "rosepine";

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
};
