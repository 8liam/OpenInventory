import type { SampleItem } from "../../data/sample/sample.types";
import { TRADE_UP } from "../../lib/trade-up/trade-up.config";
import { tradeCost } from "../../lib/trade-up/trade-up";
import type { TradeResult } from "../../lib/trade-up/trade-up.types";
import { percent, usd } from "../../utils/format/format";

export const TRADE_UP_VIEW = {
  title: "Trade-up calculator",
  text: "Pick the skins you would trade up and see what you could get. Read-only.",
  rarity: { label: "Input rarity", chosen: "Covert" },
  /** Darker than the item colours, except the chosen one. */
  rarityColors: ["#62707f", "#3b5f86", "#2c3f9a", "#532b99", "#7f1b8a", "#eb4b4b"],
  inputs: "Inputs",
  inputsLabel: "Skins to trade up",
  outcomes: "Outcomes",
  columns: { skin: "Skin", odds: "Odds", price: "Price", profit: "Profit / loss" },
} as const;

const UNKNOWN = "-";

export const TRADE_STATS = [
  { id: "cost", label: "Input cost" },
  { id: "value", label: "Expected value" },
  { id: "return", label: "Expected return" },
  { id: "chance", label: "Chance to profit" },
] as const;

export type TradeStatId = (typeof TRADE_STATS)[number]["id"];

export const pickedText = (picked: number): string => `${picked}/${TRADE_UP.inputs}`;

export const missingText = (picked: number): string =>
  `Pick ${TRADE_UP.inputs - picked} more to see what you could get.`;

export const statTexts = (
  inputs: readonly SampleItem[],
  result: TradeResult | null,
): Record<TradeStatId, string> => ({
  cost: usd(tradeCost(inputs)),
  value: result ? usd(result.expectedValue) : UNKNOWN,
  return: result ? percent(result.expectedReturn, 2) : UNKNOWN,
  chance: result ? percent(result.chanceToProfit, 2) : UNKNOWN,
});
