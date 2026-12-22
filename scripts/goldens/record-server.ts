/**
 * Records what the TypeScript server's store, catalog, prices and calculations return for the
 * fixture in fixtures/parity, for crates/server to match.
 *
 *   node scripts/goldens/record-server.ts
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { collectItems } from "../../server/items/collect.ts";
import { loadCatalog } from "../../server/items/catalog.ts";
import { buildInspectLink } from "../../server/items/inspect-link.ts";
import { getPriceBook } from "../../server/prices/prices.ts";
import {
  recordCaseStats,
  recordDashboards,
  recordHistoryPages,
  recordPrices,
  recordTradeUps,
} from "./server-calculations.ts";
import { recordDatabase } from "./server-database.ts";
import { awkwardItems, skinPile } from "./server-items.ts";
import { fixtureAccounts, freeze, gatewayOf, temporaryDatabase } from "./server-setup.ts";

const OUTPUT = new URL("../../fixtures/golden/server/", import.meta.url);
const STEAM_ID = "76561198000000000";
const PILE_IN_STORAGE = 200;
const NOTES = new Map([["41000000119", "Blue gem"]]);

const save = (name: string, text: string) => writeFileSync(new URL(name, OUTPUT), text);
/** One JSON value per line, so a changed case is a changed line. */
const saveLines = (name: string, lines: readonly unknown[]) =>
  save(`${name}.jsonl`, lines.map((line) => `${JSON.stringify(line)}\n`).join(""));

freeze();
mkdirSync(OUTPUT, { recursive: true });
const db = temporaryDatabase();
const catalog = await loadCatalog(db);
const book = await getPriceBook(db, "USD", "buff163");

const accounts = fixtureAccounts();
const collected = accounts.map((account) => collectItems(gatewayOf(account), catalog, book, NOTES));
saveLines(
  "collected",
  collected.flat().map((item) => item.view),
);

const awkward = awkwardItems();
saveLines(
  "described",
  awkward.map((item) => ({
    item,
    view: catalog.describe(item).view,
    inspectLink: buildInspectLink(item, STEAM_ID),
  })),
);
saveLines(
  "market-items",
  [...catalog.marketHashNames, "Not a listing"].map((name) => ({
    name,
    look: catalog.marketItem(name) ?? null,
  })),
);

const pile = skinPile();
const [loose, stored] = [pile.slice(PILE_IN_STORAGE), pile.slice(0, PILE_IN_STORAGE)];
const units = [{ id: "unit", name: "Unit", items: stored }];
const traded = collectItems(
  gatewayOf({ steamId: STEAM_ID, inventory: loose, units }),
  catalog,
  book,
  new Map(),
);
saveLines("skin-pile", [{ loose, stored }]);
saveLines("trade-ups", recordTradeUps(traded, catalog, book));

const everything = [...collected.flat(), ...traded];
saveLines(
  "dashboards",
  recordDashboards(
    [everything, traded, collected[0] ?? []].map((group) => group.map((item) => item.view)),
  ),
);
saveLines("prices", await recordPrices());
saveLines("case-stats", [recordCaseStats()]);
saveLines("history-pages", recordHistoryPages());

const { sql, contents } = recordDatabase();
save("database.sql", sql);
saveLines("database", [contents]);
// The catalog leaves timers running.
process.exit(0);
