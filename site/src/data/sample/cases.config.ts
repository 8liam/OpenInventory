import type { CaseRarity } from "./cases.types";

export const CASES_OPENED = 412;

export const CASE_RARITIES: readonly CaseRarity[] = [
  { rarity: "milSpec", sinceLast: 0, pulled: 336, expected: 327.7, luck: 75 },
  { rarity: "restricted", sinceLast: 6, pulled: 63, expected: 65.5, luck: 41 },
  { rarity: "classified", sinceLast: 16, pulled: 8, expected: 13.1, luck: 14 },
  { rarity: "covert", sinceLast: 54, pulled: 2, expected: 2.6, luck: 40 },
  { rarity: "gold", sinceLast: 297, pulled: 1, expected: 1, luck: 49 },
];

/** Adds up to `CASES_OPENED`. */
export const CASES_PER_MONTH = [
  3, 22, 4, 31, 14, 10, 26, 49, 0, 0, 7, 20, 110, 12, 0, 3, 3, 5, 36, 0, 9, 9, 12, 27,
] as const;
