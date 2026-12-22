import type { COLOR_SCHEMES, PALETTE_IDS, RESOLVED_SCHEMES, THEME_TOKENS } from "./theme.config.ts";

export type ThemeToken = (typeof THEME_TOKENS)[number];
export type ColorScheme = (typeof COLOR_SCHEMES)[number];
export type ResolvedScheme = (typeof RESOLVED_SCHEMES)[number];
export type PaletteId = (typeof PALETTE_IDS)[number];

/** A missing token is a compile error. */
export type ThemeVariant = Readonly<Record<ThemeToken, string>>;

/** Custom property name to value; `null` removes the property. */
export type ChartTokens = Readonly<Record<string, string | null>>;

export type Palette = {
  readonly id: PaletteId;
  readonly name: string;
  readonly light: ThemeVariant;
  readonly dark: ThemeVariant;
};
