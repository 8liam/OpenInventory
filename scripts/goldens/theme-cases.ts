/** Records what `applyTheme` writes for every palette, plus the colour maths under it. */
import { categoricalColor, dataColor, wearColor } from "../../src/lib/theme/chart-palette.ts";
import { CHART_PALETTE } from "../../src/lib/theme/chart-palette.config.ts";
import { PALETTE_LIST } from "../../src/lib/theme/palettes.config.ts";
import { PALETTE_IDS, RESOLVED_SCHEMES } from "../../src/lib/theme/theme.config.ts";
import type { PaletteId, ResolvedScheme } from "../../src/lib/theme/theme.types.ts";
import {
  darkenOklab,
  deltaE,
  simulateDeficiency,
  toHex,
  toOklab,
} from "../../src/utils/color-distance.ts";
import { contrastRatio, parseColor, relativeLuminance } from "../../src/utils/contrast.ts";
import { mixColors } from "../../src/utils/css-color.ts";
import { seededRandom } from "./random.ts";

const SEED = 77;
const HEX_RANGE = 0x1000000;

type Write = readonly [property: string, value: string | null];

/** Loaded at run time: theme.dom.ts needs the DOM types, which scripts are checked without. */
const themeDom = new URL("../../src/lib/theme/theme.dom.ts", import.meta.url).href;
const { applyTheme } = (await import(themeDom)) as {
  applyTheme: (scheme: ResolvedScheme, palette: PaletteId) => void;
};

/** Runs the real `applyTheme` against a root element that only keeps a log. */
function recordTheme(palette: PaletteId, scheme: ResolvedScheme) {
  const writes: Write[] = [];
  const dataset: Record<string, string> = {};
  const root = {
    dataset,
    style: {
      setProperty: (property: string, value: string) => writes.push([property, value]),
      removeProperty: (property: string) => writes.push([property, null]),
    },
  };
  Object.assign(globalThis, {
    document: { documentElement: root },
    window: { matchMedia: () => ({ matches: false }) },
  });
  applyTheme(scheme, palette);
  return { palette, scheme, writes, dataset };
}

function randomHexes(count: number): string[] {
  const random = seededRandom(SEED);
  return Array.from(
    { length: count },
    () =>
      `#${Math.floor(random() * HEX_RANGE)
        .toString(16)
        .padStart(6, "0")}`,
  );
}

const PARSED = [
  "#fff",
  "#A0f",
  " #a0ff69 ",
  "#0A0A0A",
  "oklch(100% 0 0)",
  "oklch(0% 0 0)",
  "oklch(62.8% 0.2577 29.23)",
  "OKLCH( 50%  .1   300. )",
  "oklch(87.1234% 0.31 142.5)",
];
const REJECTED = [
  "rebeccapurple",
  "",
  "#ffff",
  "#ggg",
  "oklch(50 0 0)",
  "oklch(50% 0.1 -20)",
  "fff",
];

function errorOf(color: string): string {
  try {
    parseColor(color);
  } catch (error) {
    if (error instanceof Error) return error.message;
  }
  throw new Error(`${color} was expected to fail`);
}

export function themeGolden() {
  const hexes = randomHexes(120);
  const colors = [...hexes, ...CHART_PALETTE.rarityHues, "#ffffff", "#000000", "#FFFF00"];
  return {
    names: PALETTE_LIST.map(({ id, name }) => [id, name]),
    themes: PALETTE_IDS.flatMap((id) => RESOLVED_SCHEMES.map((scheme) => recordTheme(id, scheme))),
    dataColors: colors.map((color) => [color, dataColor(color)]),
    categorical: Array.from({ length: 20 }, (_, index) => categoricalColor(index)),
    wear: Array.from({ length: 8 }, (_, index) => wearColor(index)),
    parsed: PARSED.map((color) => [color, parseColor(color), relativeLuminance(color)]),
    rejected: REJECTED.map((color) => [color, errorOf(color)]),
    pairs: hexes.map((color, index) => {
      const other = hexes[(index + 1) % hexes.length] ?? color;
      return {
        color,
        other,
        contrast: contrastRatio(color, other),
        deltaE: deltaE(color, other),
        oklab: toOklab(color),
        hex: toHex(parseColor(color)),
        deuteranopia: simulateDeficiency(color, "deuteranopia"),
        protanopia: simulateDeficiency(color, "protanopia"),
        darkened: darkenOklab(color, 0.7),
      };
    }),
    mixed: [
      ["var(--a)", "transparent", 12, mixColors("var(--a)", "transparent", 12)],
      ["#fff", "#000", 7.5, mixColors("#fff", "#000", 7.5)],
    ],
  };
}
