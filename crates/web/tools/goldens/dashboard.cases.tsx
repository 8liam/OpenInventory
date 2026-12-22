import type { ReactElement } from "react";
import type { UserEvent } from "@testing-library/user-event";
import { BreakdownPanel } from "~/components/breakdown-panel/breakdown-panel.component";
import { BreakdownPanelSkeleton } from "~/components/breakdown-panel/breakdown-panel.skeleton";
import { DashboardSkeleton } from "~/components/dashboard-skeleton/dashboard-skeleton.component";
import { HistoryPanel } from "~/components/history-panel/history-panel.component";
import { Insights } from "~/components/insights/insights.component";
import { InsightsSkeleton } from "~/components/insights/insights.skeleton";
import { PortfolioHero } from "~/components/portfolio-hero/portfolio-hero.component";
import { PortfolioHeroSkeleton } from "~/components/portfolio-hero/portfolio-hero.skeleton";
import type { Dashboard } from "~/lib/items/dashboard.types";
import type { GoldenCase, GoldenCases } from "./cases.types";
import { readData } from "./data";
import { routed } from "./items.cases";

export const DASHBOARDS = readData<Record<"full" | "partial" | "empty", Dashboard>>("dashboard");
const { full, partial, empty } = DASHBOARDS;

/** Presses buttons and tabs by their text, one after the other. */
function press(ui: ReactElement, ...names: readonly string[]): GoldenCase {
  return {
    ui,
    act: async (user: UserEvent, container: HTMLElement) => {
      for (const name of names) {
        const buttons = Array.from(container.querySelectorAll("button"));
        const button = buttons.find((entry) => entry.textContent?.trim() === name);
        if (!button) throw new Error(`no button ${name}`);
        await user.click(button);
      }
    },
  };
}

const breakdown = <BreakdownPanel dashboard={full} currency="USD" />;
const history = <HistoryPanel history={full.history} currency="EUR" />;

export const DASHBOARD_CASES: GoldenCases = {
  breakdown: { ui: breakdown },
  "breakdown by rarity": press(breakdown, "Rarity"),
  "breakdown by wear": press(breakdown, "Wear"),
  "breakdown by location": press(breakdown, "Location"),
  "breakdown as an h4": {
    ui: <BreakdownPanel dashboard={full} currency="USD" className="mt-4" headingLevel={4} />,
  },
  "breakdown of nothing": { ui: <BreakdownPanel dashboard={empty} currency="USD" /> },
  "breakdown skeleton": { ui: <BreakdownPanelSkeleton className="self-start" /> },
  history: { ui: history },
  "history of storage this week": press(history, "Storage units", "1W"),
  "history of inventory this year": press(history, "Inventory", "3M"),
  "history of one point": {
    ui: <HistoryPanel history={full.history.slice(-1)} currency="USD" />,
  },
  "history of nothing": { ui: <HistoryPanel history={[]} currency="USD" /> },
  hero: { ui: <PortfolioHero dashboard={full} currency="USD" /> },
  "hero with units loading": { ui: <PortfolioHero dashboard={partial} currency="USD" /> },
  "hero of nothing": { ui: <PortfolioHero dashboard={empty} currency="JPY" /> },
  "hero skeleton": { ui: <PortfolioHeroSkeleton /> },
  insights: await routed(<Insights insights={full.insights} currency="EUR" />),
  "insights of nothing": await routed(<Insights insights={empty.insights} currency="USD" />),
  "insights skeleton": { ui: <InsightsSkeleton /> },
  "dashboard skeleton": { ui: <DashboardSkeleton /> },
};
