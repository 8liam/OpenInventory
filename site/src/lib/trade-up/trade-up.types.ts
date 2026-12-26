export interface TradeResult {
  cost: number;
  expectedValue: number;
  /** Gain or loss as a share of the cost. */
  expectedReturn: number;
  chanceToProfit: number;
  /** Per outcome, in the order of the outcomes given. */
  outcomes: { price: number; profit: number }[];
}
