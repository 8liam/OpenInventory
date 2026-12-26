import type { SampleItem, TradeOutcome } from "../../data/sample/sample.types";
import { TRADE_UP } from "./trade-up.config";
import type { TradeResult } from "./trade-up.types";

const sum = (values: readonly number[]): number => values.reduce((total, value) => total + value, 0);

export const tradeCost = (inputs: readonly SampleItem[]): number =>
  sum(inputs.map((item) => item.price));

/** What the trade-up is worth, or null until enough skins are picked. */
export function tradeUp(
  inputs: readonly SampleItem[],
  outcomes: readonly TradeOutcome[],
): TradeResult | null {
  if (inputs.length !== TRADE_UP.inputs) return null;
  const cost = tradeCost(inputs);
  const averageFloat = sum(inputs.map((item) => item.float ?? 0)) / inputs.length;
  const factor = 1 + (TRADE_UP.baseFloat - averageFloat) * TRADE_UP.floatEffect;
  const priced = outcomes.map(({ odds, price }) => ({ odds, price: price * factor }));
  const expectedValue = sum(priced.map(({ odds, price }) => odds * price));
  return {
    cost,
    expectedValue,
    expectedReturn: expectedValue / cost - 1,
    chanceToProfit: sum(priced.map(({ odds, price }) => (price > cost ? odds : 0))),
    outcomes: priced.map(({ price }) => ({ price, profit: price - cost })),
  };
}
