import { CASES_PAGE } from "../cases/cases.config.ts";
import { TRADE_UP } from "../storage/storage.config.ts";

/**
 * Data-visualisation colours. UI chrome stays monotone plus lime; charts get their own palette.
 * Values are mirrored as CSS tokens (--chart-n, --wear-n) in src/index.css, and
 * chart-palette.test.ts checks the two match and that every colour holds the rules below.
 */
/** Custom property names, shared by the token writer and the var() builders. */
const token = {
  categorical: (index: number) => `--chart-${index + 1}`,
  wear: (index: number) => `--wear-${index + 1}`,
  data: (hex: string) => `--data-${hex.slice(1).toLowerCase()}`,
} as const;

export const CHART_PALETTE = {
  /**
   * Eight categorical hues for Type and Location. Lightness alternates between neighbours so
   * adjacent slices separate under deuteranopia and protanopia too; none is the accent lime.
   */
  categorical: {
    dark: ["#87bafd", "#c97409", "#2bd2c2", "#d8559b", "#b385fb", "#f3c935", "#0f99c9", "#fd968f"],
    light: ["#0051a0", "#794402", "#179a8e", "#a82571", "#9769dc", "#a18308", "#077fa8", "#bc4945"],
  },
  /** One blue family from Factory New (strongest) to Battle-Scarred (closest to the card). */
  wear: {
    dark: ["#b5e2fd", "#74ccfe", "#33b4f2", "#109bd5", "#0481b3"],
    light: ["#033d57", "#0a5475", "#046b96", "#0481b3", "#3c96c5"],
  },
  /**
   * The default palette's card surfaces, which the base chart colours are measured against.
   * chartTokens() refits them for palettes whose card is closer to a colour.
   */
  cards: { dark: "#111111", light: "#ffffff" },
  /**
   * CS2's rarity hues (Consumer to Contraband), as the inventory data carries them, plus the grey
   * for openings with no recorded rarity.
   */
  rarityHues: [
    ...Object.values(TRADE_UP.rarityColors),
    "#e4ae39",
    `#${CASES_PAGE.unknownRarityColor}`,
  ],
  /** The colour-vision deficiencies neighbouring categories must survive. */
  deficiencies: ["deuteranopia", "protanopia"],
  /** Reserved for selected, primary and live; no chart colour may sit close to it. */
  accent: "#a0ff69",
  limits: {
    /** WCAG 1.4.11 non-text contrast for a slice, bar or legend dot against the card. */
    contrast: 3,
    /** Oklab ΔE between neighbouring categories, with full colour vision. */
    adjacentDeltaE: 0.15,
    /** The same, as seen with deuteranopia or protanopia. */
    adjacentDeficiencyDeltaE: 0.1,
    /** Oklab ΔE between neighbouring steps of the wear ramp. */
    wearStepDeltaE: 0.06,
    /** Oklab ΔE every chart colour keeps from the accent lime. */
    accentDeltaE: 0.15,
  },
  /** Light-mode darkening of item-data colours (rarity hues) that miss the contrast floor on white. */
  shade: { step: 0.97, minFactor: 0.4 },
  /** Oklab lightness step used to refit a colour to a palette's card, and the most it may take. */
  fit: { step: 0.001, maxSteps: 600 },
  /** Number formatting for the oklch() strings the fit builds. */
  oklchFormat: { percent: 100, lightnessDecimals: 4, decimals: 6 },
  token,
  cssVar: {
    categorical: (index: number) => `var(${token.categorical(index)})`,
    wear: (index: number) => `var(${token.wear(index)})`,
  },
  /** For a slice with no category, such as "Other". Tested at 3.5:1 or more in every palette. */
  neutral: "var(--muted-foreground)",
} as const;
