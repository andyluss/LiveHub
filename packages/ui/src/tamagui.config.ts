import { createTamagui } from "tamagui";
import { defaultConfig, type V6Theme } from "@tamagui/config/v6";
import { colors } from "@livehub/tokens";

const dark: V6Theme = {
  ...defaultConfig.themes.dark,
  background: colors.dark.background,
  "background-hover": colors.dark.panel,
  "background-press": colors.dark.panelStrong,
  color: colors.dark.text,
  "color-hover": colors.dark.text,
  "border-color": colors.dark.border,
  "border-color-hover": colors.dark.borderStrong,
  "placeholder-color": colors.dark.textMuted,
  // Tamagui's semantic slots are intentionally mapped to LiveHub tokens.
  "accent-background": colors.dark.accent,
  "accent-color": colors.dark.accentInk,
};

const light: V6Theme = {
  ...defaultConfig.themes.light,
  background: colors.light.background,
  "background-hover": colors.light.panel,
  "background-press": colors.light.panelStrong,
  color: colors.light.text,
  "color-hover": colors.light.text,
  "border-color": colors.light.border,
  "border-color-hover": colors.light.borderStrong,
  "placeholder-color": colors.light.textMuted,
  "accent-background": colors.light.accent,
  "accent-color": colors.light.accentInk,
};

/**
 * Shared Tamagui configuration.
 * The first pass maps LiveHub color tokens into Tamagui themes; spacing/radii
 * are consumed directly from @livehub/tokens by the shared components.
 */
export const config = createTamagui({
  ...defaultConfig,
  themes: {
    ...defaultConfig.themes,
    dark,
    light,
  },
});

export type AppConfig = typeof config;

declare module "tamagui" {
  interface TamaguiCustomConfig extends AppConfig {}
}
