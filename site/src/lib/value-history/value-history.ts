import { DAILY_VALUES, SAMPLE_NOW, VALUE_HISTORY } from "../../data/sample/history.config";
import { monthDay } from "../../utils/format/format";
import { CHART, DAY, HOUR, THOUSANDS_FROM } from "./value-history.config";
import type { HistoryChart } from "./value-history.types";

const HOURLY_VALUES = VALUE_HISTORY.length - DAILY_VALUES;

const HISTORY = VALUE_HISTORY.map((value, index) => ({
  value,
  time:
    index < DAILY_VALUES
      ? SAMPLE_NOW - (DAILY_VALUES + 2 - index) * DAY
      : SAMPLE_NOW - (DAILY_VALUES + HOURLY_VALUES - 1 - index) * HOUR,
}));

const steps = (amount: number): number[] => Array.from({ length: amount }, (_, step) => step);

const scaleLabel = (value: number, top: number): string =>
  top > THOUSANDS_FROM ? `$${(value / 1000).toFixed(2)}K` : `$${value.toFixed(0)}`;

/** Draws the last `days` of the sample account. `share` is the part of the total it shows. */
export function historyChart(share: number, days: number): HistoryChart {
  const shown = HISTORY.filter(({ time }) => time >= SAMPLE_NOW - days * DAY).map((entry) => ({
    time: entry.time,
    value: entry.value * share,
  }));
  const values = shown.map(({ value }) => value);
  const lowest = Math.min(...values);
  const highest = Math.max(...values);
  const padding = (highest - lowest) * CHART.padding;
  const bottom = lowest - padding;
  const top = highest + padding;
  const start = shown[0]?.time ?? SAMPLE_NOW;
  const span = SAMPLE_NOW - start;

  const points = shown.map(({ time, value }) => ({
    time,
    value,
    x: ((time - start) / span) * CHART.width,
    y: CHART.height - ((value - bottom) / (top - bottom)) * CHART.height,
  }));
  const line = `M${points.map(({ x, y }) => `${x.toFixed(1)} ${y.toFixed(1)}`).join("L")}`;

  return {
    points,
    line,
    area: `${line}V${CHART.height}H0Z`,
    ticks: steps(CHART.ticks).map((step) =>
      scaleLabel(top - ((top - bottom) * step) / (CHART.ticks - 1), top),
    ),
    dates: steps(CHART.dates).map((step) => monthDay(start + (span * step) / (CHART.dates - 1))),
  };
}
