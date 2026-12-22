import { waitFor } from "@testing-library/react";
import type { ComponentType } from "react";
import { STORAGE_API } from "~/lib/storage/storage.config";
import type { StorageSnapshot } from "~/lib/storage/storage.types";
import {
  accountState,
  appSnapshot,
  installFakeApi,
  storageSnapshot,
  type FakeApi,
  type Responder,
} from "~test/fake-api";
import type { GoldenCase, GoldenCases } from "./cases.types";
import { DASHBOARDS } from "./dashboard.cases";
import { routed } from "./items.cases";
import { OPENINGS } from "./opening-stats.cases";

type PageCase = {
  /** The request the page makes, and the answer. No answer leaves the page waiting. */
  readonly api: string;
  readonly answer?: Responder;
  readonly snapshot?: Partial<StorageSnapshot>;
  /** What is on the page once the answer is in. */
  readonly shows: string;
  /** The button to press then. */
  readonly press?: string;
};

const REGION = '[role="region"]';
const LOADING = '[aria-busy="true"]';
const RETRY = '[role="alert"] button, [role="alert"] ~ button';
const REFUSED: Responder = () => ({ status: 400, body: { error: "No prices today." } });

/** A new account for every case: the app remembers what it loaded for the others. */
let accounts = 0;

// The route files register themselves with a generated tree, which only a dynamic import avoids.
async function loadPage(module: string): Promise<ComponentType> {
  const { Route } = (await import(module)) as {
    readonly Route: { readonly options: { readonly component?: ComponentType } };
  };
  const Page = Route.options.component;
  if (!Page) throw new Error(`${module} has no page`);
  return Page;
}

const DashboardPage = await loadPage("~/routes/index");
const CasesPage = await loadPage("~/routes/cases");

async function page(Page: ComponentType, options: PageCase): Promise<GoldenCase> {
  const { api: path, answer, snapshot, shows, press } = options;
  let api: FakeApi;
  return {
    ...(await routed(<Page />)),
    before: () => {
      api = installFakeApi();
      if (answer) api.respond(path, answer);
      else globalThis.fetch = () => new Promise(() => {});
    },
    act: async (user, container) => {
      accounts += 1;
      const account = accountState(`7656119800000${1000 + accounts}`, {
        snapshot: storageSnapshot({ revision: accounts, ...snapshot }),
      });
      await api.push(appSnapshot([account]));
      await waitFor(() => {
        if (!container.querySelector(shows)) throw new Error(`no ${shows} on the page`);
      });
      if (press) {
        const buttons = Array.from(container.querySelectorAll("button"));
        const button = buttons.find((entry) => entry.textContent?.startsWith(press));
        if (!button) throw new Error(`no button ${press}`);
        await user.click(button);
      }
      api.restore();
    },
  };
}

const dashboard = (options: Omit<PageCase, "api">) =>
  page(DashboardPage, { api: STORAGE_API.dashboard, ...options });
const cases = (options: Omit<PageCase, "api">) =>
  page(CasesPage, { api: STORAGE_API.cases, ...options });

/**
 * Answers for the kind that was asked for. happy-dom drops `light-dark()` and `max()`, so these
 * answers have no gold and no months; "rarities" and the monthly bars have cases of their own.
 */
const byKind: Responder = ({ path }) => ({
  body: path.includes("kind=tradeUp") ? OPENINGS.tradeUp : OPENINGS.noGold,
});

export const PAGE_CASES: GoldenCases = {
  "dashboard loading": await dashboard({ shows: LOADING }),
  "dashboard failed": await dashboard({ answer: REFUSED, shows: RETRY }),
  "dashboard of nothing": await dashboard({
    answer: () => ({ body: DASHBOARDS.empty }),
    shows: REGION,
  }),
  "dashboard with units loading": await dashboard({
    answer: () => ({ body: DASHBOARDS.partial }),
    snapshot: { loadingUnits: true },
    shows: REGION,
  }),
  dashboard: await dashboard({ answer: () => ({ body: DASHBOARDS.full }), shows: REGION }),
  "cases loading": await cases({ shows: LOADING }),
  "cases failed": await cases({ answer: REFUSED, shows: RETRY }),
  "cases never synced": await cases({
    answer: () => ({ body: OPENINGS.neverSynced }),
    shows: REGION,
  }),
  "cases in the first sync": await cases({
    answer: () => ({ body: OPENINGS.firstSync }),
    shows: REGION,
  }),
  cases: await cases({ answer: byKind, shows: REGION }),
  "cases of trade-ups": await cases({ answer: byKind, shows: REGION, press: "Trade-ups" }),
  "cases waiting for another kind": await cases({
    answer: () => ({ body: OPENINGS.noGold }),
    shows: REGION,
    press: "Trade-ups",
  }),
};
