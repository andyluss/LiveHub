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
