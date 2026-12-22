import { fireEvent } from "@testing-library/react";
import { act } from "react";
import { BarList } from "~/components/bar-list/bar-list.component";
import { BarListSkeleton } from "~/components/bar-list/bar-list.skeleton";
import { ChangeLine } from "~/components/change-line/change-line.component";
import { DonutChart } from "~/components/donut-chart/donut-chart.component";
import { DonutChartSkeleton } from "~/components/donut-chart/donut-chart.skeleton";
import { FlashBurst } from "~/components/flash-burst/flash-burst.component";
import { Flashbang } from "~/components/flashbang/flashbang.component";
import { LoadingRegion } from "~/components/loading-region/loading-region.component";
import { MoneyFigure } from "~/components/money-figure/money-figure.component";
import { MonthlyBars } from "~/components/monthly-bars/monthly-bars.component";
import { UpdatedHeader } from "~/components/updated-header/updated-header.component";
import { ValueChart } from "~/components/value-chart/value-chart.component";
import { ViewToggle } from "~/components/view-toggle/view-toggle.component";
import { getPalette } from "~/lib/theme/theme";
import type { GoldenCases } from "./cases.types";

const noop = () => {};
const MINUTE_MS = 60_000;
const HOUR_MS = 60 * MINUTE_MS;
/** Local time, so the labels are the same wherever this and the comparison run. */
const START = new Date(2026, 0, 5, 12).getTime();
const SLICES = [
  { label: "Rifles", value: 71.5, count: 1300, color: "#111111" },
  { label: "Pistols", value: 20.25, count: 1, color: "var(--chart-2)" },
  { label: "Knives", value: 8.25, count: 4, color: "" },
] as const;
const PLAIN_SLICES = SLICES.map(({ label, value, count }) => ({ label, value, count }));

function points(stepHours: number, values: readonly number[]) {
  return values.map((value, index) => ({ takenAt: START + index * stepHours * HOUR_MS, value }));
}

function months(count: number) {
  return Array.from({ length: count }, (_, index) => ({
    month: `${2020 + Math.floor(index / 12)}-${String((index % 12) + 1).padStart(2, "0")}`,
    count: index * 700,
  }));
}

function hoverCircle(leave: boolean) {
  return async (_user: unknown, container: HTMLElement) => {
    const circle = container.querySelectorAll("circle")[1];
    if (!circle) return;
    await act(async () => void fireEvent.pointerEnter(circle));
    if (leave) await act(async () => void fireEvent.pointerLeave(circle));
  };
}

const DAILY = points(24, [100, 120.5, 90, 90, 1310.25, 1200]);

export const FIGURE_CASES: GoldenCases = {
  "loading region": {
    ui: (
      <LoadingRegion className="mt-4">
        <i>x</i>
      </LoadingRegion>
    ),
  },
  "loading region bare": { ui: <LoadingRegion>x</LoadingRegion> },
  "money figure": { ui: <MoneyFigure amount={1234.56} currency="USD" className="text-4xl" /> },
  "money figure without cents": { ui: <MoneyFigure amount={-1234} currency="JPY" /> },
  "change line": { ui: <ChangeLine currency="USD" change={{ day: 5, week: -2.5, month: 0 }} /> },
  "change line partly known": {
    ui: <ChangeLine currency="EUR" change={{ day: null, week: 12, month: null }} />,
  },
  "change line unknown": {
    ui: <ChangeLine currency="USD" change={{ day: null, week: null, month: null }} />,
  },
  "updated header": {
    ui: (
      <UpdatedHeader
        title="Dashboard"
        priceUpdatedAt={Date.now() - 3 * MINUTE_MS}
        source="Steam"
        account="Alpha"
      >
        <button type="button">Refresh</button>
      </UpdatedHeader>
    ),
  },
  "updated header without a time": {
    ui: <UpdatedHeader title="Dashboard" priceUpdatedAt={null} source="Steam" />,
  },
  "flash burst": { ui: <FlashBurst variant={getPalette("nord").dark} className="size-4" /> },
  flashbang: { ui: <Flashbang variant={getPalette("dracula").light} angle={8} /> },
  "flashbang default angle": {
    ui: <Flashbang variant={getPalette("default").dark} className="shrink-0" />,
  },
  "bar list": { ui: <BarList slices={PLAIN_SLICES} currency="USD" /> },
  "bar list with counts and a limit": {
    ui: <BarList slices={SLICES} currency="USD" showValue={false} limit={2} />,
  },
  "bar list highlighted": {
    ui: <BarList slices={SLICES} currency="USD" activeLabel="Pistols" onActiveChange={noop} />,
  },
  "bar list of nothing": {
    ui: <BarList slices={[{ label: "Zero", value: 0, count: 0 }]} currency="USD" />,
  },
  "bar list skeleton": { ui: <BarListSkeleton rows={2} /> },
  donut: { ui: <DonutChart slices={SLICES} currency="USD" totalLabel="Total" /> },
  "donut highlighted from outside": {
    ui: <DonutChart slices={SLICES} currency="USD" totalLabel="Total" activeLabel="Knives" />,
  },
  "donut hovered": {
    ui: (
      <DonutChart
        slices={SLICES}
        currency="USD"
        totalLabel="Total"
        formatValue={(value) => `${value} items`}
      />
    ),
    act: hoverCircle(false),
  },
  "donut left": {
    ui: <DonutChart slices={SLICES} currency="USD" totalLabel="Total" />,
    act: hoverCircle(true),
  },
  "donut of nothing": { ui: <DonutChart slices={[]} currency="USD" totalLabel="Total" /> },
  "donut skeleton": { ui: <DonutChartSkeleton /> },
  "value chart by day": { ui: <ValueChart points={DAILY} currency="USD" tone="up" /> },
  "value chart by hour": {
    ui: <ValueChart points={points(5, [1520, 1540, 1530])} currency="EUR" tone="up" />,
  },
  "value chart flat": { ui: <ValueChart points={points(12, [0, 0])} currency="USD" tone="up" /> },
  "value chart of one point": {
    ui: <ValueChart points={DAILY.slice(0, 1)} currency="USD" tone="up" />,
  },
  "value chart hovered": {
    ui: <ValueChart points={DAILY} currency="USD" tone="up" />,
    act: async (_user, container) => {
      const chart = container.querySelector("svg");
      if (chart) await act(async () => void fireEvent.pointerMove(chart, { clientX: 700 }));
    },
  },
  "monthly bars few": { ui: <MonthlyBars months={months(3)} />, server: true },
  "monthly bars labelled": { ui: <MonthlyBars months={months(8)} />, server: true },
  "monthly bars many": { ui: <MonthlyBars months={months(30)} /> },
  "monthly bars none": { ui: <MonthlyBars months={[]} /> },
  "view toggle": { ui: <ViewToggle value="grid" onChange={noop} /> },
};
