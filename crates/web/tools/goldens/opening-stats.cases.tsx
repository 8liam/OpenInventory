import { CaseRarityInsights } from "~/components/case-rarity-insights/case-rarity-insights.component";
import { CaseSummary } from "~/components/case-summary/case-summary.component";
import { CasesSkeleton } from "~/components/cases-skeleton/cases-skeleton.component";
import { KindPills } from "~/components/kind-pills/kind-pills.component";
import { OpeningList } from "~/components/opening-list/opening-list.component";
import { PulledList } from "~/components/pulled-list/pulled-list.component";
import type { CasesResponse } from "~/lib/cases/cases.types";
import type { GoldenCases } from "./cases.types";
import { readData } from "./data";

type Response =
  | "case"
  | "tradeUp"
  | "beginner"
  | "unknown"
  | "capsuleEmpty"
  | "firstSync"
  | "neverSynced"
  | "noGold";

export const OPENINGS = readData<Record<Response, CasesResponse>>("cases");
const { stats } = OPENINGS.case;
const noop = () => {};

export const OPENING_STATS_CASES: GoldenCases = {
  "summary of cases": { ui: <CaseSummary stats={stats} /> },
  "summary before the first gold": { ui: <CaseSummary stats={OPENINGS.beginner.stats} /> },
  "summary of trade-ups": { ui: <CaseSummary stats={OPENINGS.tradeUp.stats} /> },
  "summary of souvenirs": {
    ui: <CaseSummary stats={{ ...OPENINGS.capsuleEmpty.stats, kind: "souvenir" }} />,
  },
  "kind pills": { ui: <KindPills selected="souvenir" counts={stats.kindCounts} onSelect={noop} /> },
  "kind pills loading": { ui: <KindPills selected="case" onSelect={noop} /> },
  // Server output: happy-dom drops `light-dark()` colours.
  rarities: { ui: <CaseRarityInsights stats={stats} />, server: true },
  "rarities of a beginner": {
    ui: <CaseRarityInsights stats={OPENINGS.beginner.stats} />,
    server: true,
  },
  "rarities none known": {
    ui: <CaseRarityInsights stats={OPENINGS.unknown.stats} />,
    server: true,
  },
  "rarest openings": { ui: <OpeningList openings={stats.rarest} emptyText="None yet." /> },
  "recent openings": { ui: <OpeningList openings={stats.recent} emptyText="None yet." /> },
  "no openings": { ui: <OpeningList openings={[]} emptyText="None yet." /> },
  "pulled items": { ui: <PulledList items={stats.topItems} /> },
  "no pulled items": { ui: <PulledList items={[]} /> },
  "cases skeleton": { ui: <CasesSkeleton /> },
  "cases body skeleton": { ui: <CasesSkeleton onlyBody /> },
};
