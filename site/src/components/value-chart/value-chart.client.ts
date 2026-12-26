import { historyChart } from "../../lib/value-history/value-history";
import { CHART } from "../../lib/value-history/value-history.config";
import type { HistoryPoint } from "../../lib/value-history/value-history.types";
import { find, findAll, press } from "../../utils/dom/dom";
import { monthDay, usd } from "../../utils/format/format";
import { RANGES, SERIES, START, VALUE_CHART } from "./value-chart.config";

const setTexts = (elements: readonly HTMLElement[], texts: readonly string[]): void =>
  elements.forEach((element, index) => {
    element.textContent = texts[index] ?? "";
  });

const closest = (points: readonly HistoryPoint[], x: number): HistoryPoint | undefined =>
  points.reduce<HistoryPoint | undefined>(
    (best, point) => (best && Math.abs(best.x - x) <= Math.abs(point.x - x) ? best : point),
    undefined,
  );

export function startValueChart(root: HTMLElement): void {
  const canvas = find(root, ".value-chart__canvas", HTMLElement);
  const line = find(canvas, ".value-chart__line", SVGPathElement);
  const area = find(canvas, ".value-chart__area", SVGPathElement);
  const rule = find(canvas, ".value-chart__rule", HTMLElement);
  const dot = find(canvas, ".value-chart__dot", HTMLElement);
  const readout = find(canvas, ".value-chart__readout", HTMLElement);
  const ticks = findAll(root, ".value-chart__ticks span", HTMLElement);
  const dates = findAll(root, ".value-chart__dates span", HTMLElement);
  const seriesButtons = findAll(root, "[data-series]", HTMLButtonElement);
  const rangeButtons = findAll(root, "[data-range]", HTMLButtonElement);

  let share: number = START.series.share;
  let days: number = START.range.days;
  let chart = historyChart(share, days);

  const draw = (): void => {
    chart = historyChart(share, days);
    line.setAttribute("d", chart.line);
    area.setAttribute("d", chart.area);
    setTexts(ticks, chart.ticks);
    setTexts(dates, chart.dates);
  };

  seriesButtons.forEach((button, index) =>
    button.addEventListener("click", () => {
      share = SERIES[index]?.share ?? share;
      press(seriesButtons, button);
      draw();
    }),
  );
  rangeButtons.forEach((button, index) =>
    button.addEventListener("click", () => {
      days = RANGES[index]?.days ?? days;
      press(rangeButtons, button);
      draw();
    }),
  );
  canvas.addEventListener("pointermove", (event) => {
    const box = canvas.getBoundingClientRect();
    const point = closest(chart.points, ((event.clientX - box.left) / box.width) * CHART.width);
    if (!point) return;
    const left = `${(point.x / CHART.width) * 100}%`;
    const flip = point.x / CHART.width > VALUE_CHART.flipFrom;
    canvas.classList.add("is-read");
    rule.style.left = left;
    dot.style.left = left;
    dot.style.top = `${(point.y / CHART.height) * 100}%`;
    readout.style.left = left;
    readout.style.transform = flip
      ? `translateX(calc(-100% - ${VALUE_CHART.readoutGap}px))`
      : `translateX(${VALUE_CHART.readoutGap}px)`;
    readout.textContent = `${monthDay(point.time)}  ${usd(point.value)}`;
  });
}
