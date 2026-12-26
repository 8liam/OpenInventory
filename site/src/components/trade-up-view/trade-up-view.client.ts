import { TRADE_ITEMS } from "../../data/sample/items.config";
import { TRADE_OUTCOMES } from "../../data/sample/outcomes.config";
import { tradeUp } from "../../lib/trade-up/trade-up";
import { TRADE_UP } from "../../lib/trade-up/trade-up.config";
import { find, findAll } from "../../utils/dom/dom";
import { usd } from "../../utils/format/format";
import { missingText, pickedText, statTexts, TRADE_STATS } from "./trade-up-view.config";

export function startTradeUpView(root: HTMLElement): void {
  const buttons = findAll(root, "button[aria-pressed]", HTMLButtonElement);
  const picked = find(root, "[data-picked]", HTMLElement);
  const missing = find(root, "[data-missing]", HTMLElement);
  const missingCell = find(missing, "td", HTMLElement);
  const stats = TRADE_STATS.map(({ id }) => ({
    id,
    element: find(root, `[data-stat=${id}]`, HTMLElement),
  }));
  const outcomes = findAll(root, "[data-outcome]", HTMLElement).map((row) => ({
    row,
    price: find(row, "[data-price]", HTMLElement),
    profit: find(row, "[data-profit]", HTMLElement),
  }));
  const chosen = new Set(TRADE_ITEMS.slice(0, TRADE_UP.inputs));

  const draw = (): void => {
    const inputs = [...chosen];
    const result = tradeUp(inputs, TRADE_OUTCOMES);
    const texts = statTexts(inputs, result);
    for (const { id, element } of stats) element.textContent = texts[id];
    picked.textContent = pickedText(inputs.length);
    outcomes.forEach(({ row, price, profit }, index) => {
      const outcome = result?.outcomes[index];
      row.hidden = !outcome;
      if (!outcome) return;
      price.textContent = usd(outcome.price);
      profit.textContent = usd(outcome.profit);
    });
    missing.hidden = result !== null;
    missingCell.textContent = missingText(inputs.length);
  };

  buttons.forEach((button, index) => {
    const item = TRADE_ITEMS[index];
    if (!item) return;
    button.addEventListener("click", () => {
      if (!chosen.delete(item) && chosen.size < TRADE_UP.inputs) chosen.add(item);
      button.setAttribute("aria-pressed", String(chosen.has(item)));
      draw();
    });
  });
}
