/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { contrastRatio } from "../../utils/contrast.ts";
import { deltaE, simulateDeficiency, toOklab } from "../../utils/color-distance.ts";
import { CHART_PALETTE } from "./chart-palette.config.ts";
import { categoricalColor, chartTokens, dataColor, wearColor } from "./chart-palette.ts";
import { PALETTE_LIST } from "./palettes.config.ts";

const { categorical, wear, cards, accent, limits } = CHART_PALETTE;
const THEMES = ["dark", "light"] as const;
const RARITY_HUES = CHART_PALETTE.rarityHues;
const LIGHT_DARK = /light-dark\((#[0-9a-f]{6}), (#[0-9a-f]{6})\)/;

/** Neighbours in a donut, including the last slice back round to the first. */
function ringPairs<T>(list: readonly T[]): [T, T][] {
  return list.map((item, index) => [item, list[(index + 1) % list.length] as T]);
}

for (const palette of PALETTE_LIST) {
  for (const theme of THEMES) {
    const card = palette[theme].card;
    const tokens = chartTokens(palette.id, theme);
    const series = (name: "chart" | "wear", length: number): string[] =>
      Array.from({ length }, (_, index) => tokens[`--${name}-${index + 1}`] ?? "");
    const colors = {
      categorical: series("chart", categorical[theme].length),
      wear: series("wear", wear[theme].length),
    };
    const label = `${palette.id} ${theme}`;

    test(`${label} chart colours clear ${limits.contrast}:1 on the card`, () => {
      for (const color of [...colors.categorical, ...colors.wear]) {
        const ratio = contrastRatio(color, card);
        assert.ok(ratio >= limits.contrast, `${color} on ${card}: ${ratio.toFixed(2)}`);
      }
    });

    test(`${label} neighbouring categories stay apart, with and without colour vision`, () => {
      for (const [a, b] of ringPairs(colors.categorical)) {
        const distance = deltaE(a, b);
        assert.ok(distance >= limits.adjacentDeltaE, `${a} vs ${b}: ΔE ${distance.toFixed(3)}`);
        for (const deficiency of CHART_PALETTE.deficiencies) {
          const seen = deltaE(simulateDeficiency(a, deficiency), simulateDeficiency(b, deficiency));
          assert.ok(
            seen >= limits.adjacentDeficiencyDeltaE,
            `${a} vs ${b} (${deficiency}): ΔE ${seen.toFixed(3)}`,
          );
        }
      }
    });

    test(`${label} wear ramp steps apart and fades toward the card`, () => {
      const ramp = colors.wear;
      for (let step = 1; step < ramp.length; step += 1) {
        const [previous, current] = [ramp[step - 1] ?? "", ramp[step] ?? ""];
        const distance = deltaE(previous, current);
        assert.ok(distance >= limits.wearStepDeltaE, `${previous} vs ${current}: ${distance}`);
        assert.ok(
          contrastRatio(current, card) < contrastRatio(previous, card),
          `${current} should sit closer to the card than ${previous}`,
        );
      }
    });

    test(`${label} no chart colour passes for the accent lime`, () => {
      for (const color of [...colors.categorical, ...colors.wear]) {
        const distance = deltaE(color, accent);
        assert.ok(distance >= limits.accentDeltaE, `${color}: ΔE ${distance.toFixed(3)}`);
      }
    });
  }
}

for (const theme of THEMES) {
  test(`${theme} CSS tokens match the config`, () => {
    const css = readFileSync(new URL("../../index.css", import.meta.url), "utf8").replace(
      /\r\n/g,
      "\n",
    );
    const selector = theme === "dark" ? '[data-theme="dark"] {' : ':root,\n[data-theme="light"] {';
    const blocks = css
      .split(selector)
      .slice(1)
      .map((body) => body.slice(0, body.indexOf("}")));
    const block = blocks.find((body) => body.includes("--chart-1:")) ?? "";
    const expected = [
      ...categorical[theme].map((value, index) => [`--chart-${index + 1}`, value]),
      ...wear[theme].map((value, index) => [`--wear-${index + 1}`, value]),
    ];
    for (const [token, value] of expected) {
      assert.ok(block.includes(`${token}: ${value};`), `${theme} ${token} should be ${value}`);
    }
  });
}

test("the default palette keeps the base chart colours and sets no rarity overrides", () => {
  for (const theme of THEMES) {
    assert.deepEqual(chartTokens("default", theme), {
      ...Object.fromEntries(categorical[theme].map((value, i) => [`--chart-${i + 1}`, value])),
      ...Object.fromEntries(wear[theme].map((value, i) => [`--wear-${i + 1}`, value])),
      ...Object.fromEntries(RARITY_HUES.map((hue) => [`--data-${hue.slice(1)}`, null])),
    });
  }
});

test("rarity hues clear the floor on every palette card", () => {
  for (const palette of PALETTE_LIST) {
    for (const theme of THEMES) {
      const tokens = chartTokens(palette.id, theme);
      for (const hue of RARITY_HUES) {
        const fallback = LIGHT_DARK.exec(dataColor(hue));
        const base = fallback?.[theme === "light" ? 1 : 2] ?? hue;
        const color = tokens[`--data-${hue.slice(1)}`] ?? base;
        const ratio = contrastRatio(color, palette[theme].card);
        assert.ok(ratio >= limits.contrast, `${palette.id} ${theme} ${hue}: ${ratio.toFixed(2)}`);
      }
    }
  }
});

test("categorical and wear helpers hand out tokens, cycling and clamping", () => {
  assert.equal(categoricalColor(0), "var(--chart-1)");
  assert.equal(categoricalColor(categorical.dark.length), "var(--chart-1)");
  assert.equal(wearColor(0), "var(--wear-1)");
  assert.equal(wearColor(99), `var(--wear-${wear.dark.length})`);
});

test("rarity hues keep their exact colour on dark and clear the floor on light", () => {
  for (const hue of RARITY_HUES) {
    const color = dataColor(hue);
    const match = LIGHT_DARK.exec(color);
    const [lightValue, darkValue] = match ? [match[1] ?? "", match[2] ?? ""] : [hue, hue];
    assert.equal(darkValue, hue);
    assert.ok(contrastRatio(darkValue, cards.dark) >= limits.contrast, `${hue} on dark`);
    assert.ok(
      contrastRatio(lightValue, cards.light) >= limits.contrast,
      `${hue} light ${lightValue}`,
    );
    // Darkening keeps the hue: the Oklab a/b direction barely turns.
    const [, a1, b1] = toOklab(hue);
    const [, a2, b2] = toOklab(lightValue);
    const turn = Math.abs(Math.atan2(b1, a1) - Math.atan2(b2, a2));
    assert.ok(turn < 0.35, `${hue} hue turned ${turn.toFixed(2)} rad`);
  }
});
