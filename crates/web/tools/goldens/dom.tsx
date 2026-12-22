// Records the DOM the React components render, for the Rust components to be compared with.
// Run from the repository root, with its node_modules installed:
//   TZ=Etc/GMT-10 node --import ./test/setup/register.ts crates/web/tools/goldens/dom.tsx
import { mkdirSync, writeFileSync } from "node:fs";
import { cleanup, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { act } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { accountState, appSnapshot, STEAM_ID_A } from "~test/fake-api";
import type { GoldenCase, GoldenCases } from "./cases.types";
import { DASHBOARD_CASES } from "./dashboard.cases";
import { FIGURE_CASES } from "./figures.cases";
import { ITEM_LIST_CASES } from "./item-lists.cases";
import { ITEM_CASES } from "./items.cases";
import { OPENING_STATS_CASES } from "./opening-stats.cases";
import { PAGE_CASES } from "./pages.cases";
import { PRIMITIVE_CASES } from "./primitives.cases";
import { SELECT_CASES } from "./select.cases";
import { STORAGE_CASES } from "./storage.cases";
import { SETTINGS_CASES } from "./settings.cases";
import { SHELL_CASES } from "./shell.cases";
import { SYNC_BANNER_CASES } from "./sync-banner.cases";
import { TABLE_CASES } from "./data-table.cases";
import { TERMINAL_CASES } from "./terminals.cases";
import { TRADE_UP_CASES } from "./tradeup.cases";
import { WATCHLIST_CASES } from "./watchlist.cases";

const OUT = "fixtures/golden/dom";
/** UTC+10, the zone the browser tests run in. */
const GOLDEN_UTC_OFFSET_MINUTES = -600;
if (new Date().getTimezoneOffset() !== GOLDEN_UTC_OFFSET_MINUTES)
  throw new Error("Record with TZ=Etc/GMT-10, or the dates differ from the browser tests");

const GROUPS: Readonly<Record<string, GoldenCases>> = {
  primitives: PRIMITIVE_CASES,
  figures: FIGURE_CASES,
  items: ITEM_CASES,
  "item-lists": ITEM_LIST_CASES,
  storage: STORAGE_CASES,
  select: SELECT_CASES,
  "data-table": TABLE_CASES,
  dashboard: DASHBOARD_CASES,
  "opening-stats": OPENING_STATS_CASES,
  pages: PAGE_CASES,
  terminals: TERMINAL_CASES,
  tradeup: TRADE_UP_CASES,
  watchlist: WATCHLIST_CASES,
  "sync-banner": SYNC_BANNER_CASES,
  shell: SHELL_CASES,
  settings: SETTINGS_CASES,
};

mkdirSync(OUT, { recursive: true });
for (const [group, cases] of Object.entries(GROUPS)) {
  const recorded: Record<string, string> = {};
  for (const [name, golden] of Object.entries(cases)) recorded[name] = numberIds(await record(golden));
  writeFileSync(`${OUT}/${group}.json`, `${JSON.stringify(recorded, null, 2)}\n`);
  console.log(`${group}: ${Object.keys(recorded).length} cases`);
}
process.exit(0);

async function record(golden: GoldenCase): Promise<string> {
  const { ui, before, act: steps, server, portal, api } = golden;
  before?.();
  if (server) return renderToStaticMarkup(ui);
  const connected = api?.();
  const { container } = render(ui);
  await connected?.push(appSnapshot([accountState(STEAM_ID_A)]));
  await steps?.(userEvent.setup({ document }), container);
  await act(async () => {});
  const html = portal ? document.querySelector(portal)?.outerHTML : container.innerHTML;
  if (html === undefined) throw new Error(`nothing matches ${portal}`);
  cleanup();
  connected?.restore();
  return html;
}

/** Counts `useId` ids from zero in every case, so adding a case leaves the others as they were. */
function numberIds(html: string): string {
  const ids: string[] = [];
  return html.replace(/_r_\w+?_/gi, (id) => {
    if (!ids.includes(id)) ids.push(id);
    return `_r_${ids.indexOf(id)}_`;
  });
}
