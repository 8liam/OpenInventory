import type { RarityId } from "./sample.types";

export interface CaseRarity {
  rarity: RarityId;
  sinceLast: number;
  pulled: number;
  expected: number;
  /** Where the pulls sit between unlucky (0) and lucky (100). */
  luck: number;
}
