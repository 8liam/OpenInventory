import { OKLAB } from "../../utils/contrast.config.ts";
import { contrastRatio, parseColor } from "../../utils/contrast.ts";
import {
  darkenOklab,
  deltaE,
  simulateDeficiency,
  toHex,
  toOklab,
} from "../../utils/color-distance.ts";
import { CHART_PALETTE } from "./chart-palette.config.ts";
import { PALETTES } from "./palettes.config.ts";
import type { ChartTokens, PaletteId, ResolvedScheme } from "./theme.types.ts";

const { categorical, wear, cssVar, token, cards, limits, shade, fit, rarityHues, deficiencies } =
  CHART_PALETTE;
const { percent, lightnessDecimals, decimals } = CHART_PALETTE.oklchFormat;
const knownRarities: ReadonlySet<string> = new Set(rarityHues);

/** The categorical token for the slice at `index`, cycling past the last colour. */
export function categoricalColor(index: number): string {
  return cssVar.categorical(index % categorical.dark.length);
}

/** The wear-ramp token for step `index` (0 is Factory New), clamped to the ramp. */
export function wearColor(index: number): string {
  return cssVar.wear(Math.min(Math.max(index, 0), wear.dark.length - 1));
}

/** A hex colour from Oklab coordinates, through the oklch() form parseColor reads. */
function fromOklab(lightness: number, a: number, b: number): string {
  const turn = OKLAB.degreesPerHalfTurn * 2;
  const hue = ((Math.atan2(b, a) * OKLAB.degreesPerHalfTurn) / Math.PI + turn) % turn;
  const light = (Math.min(1, Math.max(0, lightness)) * percent).toFixed(lightnessDecimals);
  const chroma = Math.hypot(a, b).toFixed(decimals);
  return toHex(parseColor(`oklch(${light}% ${chroma} ${hue.toFixed(decimals)})`));
}

/** Moves Oklab lightness by `delta`, keeping hue and chroma. */
function shiftLightness(color: string, delta: number): string {
  const [lightness, a, b] = toOklab(color);
  return fromOklab(lightness + delta, a, b);
}

/** One lightness step away from the card: lighter on dark, darker on light. */
function awayStep(scheme: ResolvedScheme): number {
  return scheme === "dark" ? fit.step : -fit.step;
}

/** The smallest lightness move that clears the contrast floor on `card`. */
function fitToCard(color: string, card: string, scheme: ResolvedScheme): string {
  let fitted = color;
  for (let step = 1; step <= fit.maxSteps; step += 1) {
    if (contrastRatio(fitted, card) >= limits.contrast) break;
    fitted = shiftLightness(color, awayStep(scheme) * step);
  }
  return fitted;
}

/** Whether two neighbouring categories read as different, with and without colour vision. */
function slicesApart(first: string, second: string): boolean {
  return (
    deltaE(first, second) >= limits.adjacentDeltaE &&
    deficiencies.every(
      (kind) =>
        deltaE(simulateDeficiency(first, kind), simulateDeficiency(second, kind)) >=
        limits.adjacentDeficiencyDeltaE,
    )
  );
}

/**
 * Fits each category to `card`. A fit can crowd a neighbour, so the one of the pair that already
 * stands out more moves further from the card until the two read apart again.
 */
function fitSlices(
  colors: readonly string[],
  card: string,
  scheme: ResolvedScheme,
): readonly string[] {
  const fitted = colors.map((color) => fitToCard(color, card, scheme));
  if (fitted.every((color, index) => color === colors[index])) return fitted;
  fitted.forEach((_, index) => {
    const next = (index + 1) % fitted.length;
    const [a, b] = [fitted[index] ?? "", fitted[next] ?? ""];
    const aStandsOut = contrastRatio(a, card) > contrastRatio(b, card);
    const [moving, other, target] = aStandsOut ? [a, b, index] : [b, a, next];
    let moved = moving;
    for (let step = 1; step <= fit.maxSteps && !slicesApart(moved, other); step += 1) {
      moved = shiftLightness(moving, awayStep(scheme) * step);
    }
    fitted[target] = moved;
  });
  return fitted;
}

/** Evenly spaced Oklab steps from `start` to `end`, both included. */
function interpolate(start: string, end: string, length: number): string[] {
  const from = toOklab(start);
  const to = toOklab(end);
  return Array.from({ length }, (_, index) => {
    if (index === 0) return start;
    if (index === length - 1) return end;
    const t = index / (length - 1);
    const mix = (channel: 0 | 1 | 2) => from[channel] + (to[channel] - from[channel]) * t;
    return fromOklab(mix(0), mix(1), mix(2));
  });
}

const stepsApart = (ramp: readonly string[]): boolean =>
  ramp.every(
    (color, index) => index === 0 || deltaE(ramp[index - 1] ?? "", color) >= limits.wearStepDeltaE,
  );

const fades = (ramp: readonly string[], card: string): boolean =>
  ramp.every(
    (color, index) =>
      index === 0 || contrastRatio(color, card) < contrastRatio(ramp[index - 1] ?? "", card),
  );

/**
 * The wear ramp for `card`. Only the failing steps move if the ramp still steps apart and fades.
 * Otherwise fitting the faint end crowds its neighbours, so the ramp is respaced between its
 * strongest step and the fitted faintest one.
 */
function fitRamp(ramp: readonly string[], card: string, scheme: ResolvedScheme): readonly string[] {
  const each = ramp.map((color) => fitToCard(color, card, scheme));
  if (each.every((color, index) => color === ramp[index])) return ramp;
  if (stepsApart(each) && fades(each, card)) return each;
  const first = ramp[0] ?? "";
  const end = each.at(-1) ?? "";
  let fitted = interpolate(first, end, ramp.length);
  for (let step = 1; step <= fit.maxSteps && !stepsApart(fitted); step += 1) {
    fitted = interpolate(shiftLightness(first, awayStep(scheme) * step), end, ramp.length);
  }
  return fitted;
}

/** The light-card version of an item-data colour: darkened in Oklab until it clears the floor. */
function shadeForLight(hex: string): string {
  let factor = 1;
  let shaded = hex;
  while (contrastRatio(shaded, cards.light) < limits.contrast && factor > shade.minFactor) {
    factor *= shade.step;
    shaded = darkenOklab(hex, factor);
  }
  return shaded;
}

/**
 * The chart custom properties for a palette and scheme. Colours that clear the floor on the
 * palette's card keep their base value. A `null` rarity entry means dataColor's own value holds.
 */
export function chartTokens(paletteId: PaletteId, scheme: ResolvedScheme): ChartTokens {
  const card = PALETTES[paletteId][scheme].card;
  const slices = fitSlices(categorical[scheme], card, scheme).map((color, index) => [
    token.categorical(index),
    color,
  ]);
  const ramp = fitRamp(wear[scheme], card, scheme).map((color, index) => [
    token.wear(index),
    color,
  ]);
  const rarities = rarityHues.map((hue) => {
    const base = scheme === "light" ? shadeForLight(hue) : hue;
    const fitted = fitToCard(base, card, scheme);
    return [token.data(hue), fitted === base ? null : fitted];
  });
  return Object.fromEntries([...slices, ...ramp, ...rarities]);
}

/**
 * An item-data colour (a CS2 rarity hue) made safe on the card. Dark mode keeps it exactly; in
 * light mode, a hue that misses the contrast floor on white is darkened in Oklab until it clears,
 * so the hue stays recognisable. Colours that already pass come back unchanged. Known rarity hues
 * read through a custom property so a palette with a closer card can override them.
 */
export function dataColor(hex: string): string {
  const shaded = shadeForLight(hex);
  const base = shaded === hex ? hex : `light-dark(${shaded}, ${hex})`;
  return knownRarities.has(hex.toLowerCase()) ? `var(${token.data(hex)}, ${base})` : base;
}
