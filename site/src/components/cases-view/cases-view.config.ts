import { CASES_OPENED } from "../../data/sample/cases.config";
import type { IconName } from "../icon/icon.types";

export const CASES_VIEW = {
  title: "Case openings",
  text: "Read from your Steam inventory history.",
  action: { icon: "refresh" satisfies IconName, label: "Sync history" },
  /** The first one is shown. */
  kinds: [
    { label: `Cases ${CASES_OPENED}`, wideOnly: false },
    { label: "Souvenirs 31", wideOnly: false },
    { label: "Capsules 997", wideOnly: false },
    { label: "Trade-ups 16", wideOnly: true },
    { label: "Drops 466", wideOnly: true },
  ],
  opened: "Cases opened",
  facts: [
    { label: "Gold", value: "1" },
    { label: "Cases to first gold", value: "115" },
    { label: "StatTrak", value: "39" },
  ],
  sinceLast: "Cases since last pull",
  odds: "Your drops vs case odds",
  pulled: "What you pulled",
  perMonth: "Cases per month",
} as const;

export const pulledText = (pulled: number): string => `${pulled} pulled`;
export const expectedText = (expected: number): string => `${expected.toFixed(1)} expected`;

/** In percent. Keeps a month without cases visible as a line. */
export const SMALLEST_BAR = 0.8;
