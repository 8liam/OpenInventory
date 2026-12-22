/** What a page looks like after a click, a hover or some typing. */
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import type { ApiGolden } from "../../api/api.types.ts";
import { ACCOUNTS, PATHS } from "../../parity.config.ts";
import type { Page } from "../playwright.types.ts";
import { settle } from "../settle.ts";
import type { ShotState } from "../shots.types.ts";

const button = (page: Page, name: string | RegExp) => page.getByRole("button", { name }).first();
const click = (name: string | RegExp) => (page: Page) => button(page, name).click();
const openSelect = (name: string) => (page: Page) => page.getByRole("combobox", { name }).click();

/** Picks an option of a select by its text. */
async function choose(page: Page, select: string, option: string | RegExp): Promise<void> {
  await page.getByRole("combobox", { name: select }).click();
  await page.getByRole("option", { name: option }).first().click();
}

async function selectRows(page: Page, count: number): Promise<void> {
  for (let index = 0; index < count; index++)
    await page.getByRole("checkbox", { name: "Select row" }).nth(index).click();
}

const search = (text: string) => (page: Page) =>
  page.getByRole("textbox", { name: "Search items" }).fill(text);

const DRAGON_LORE = "/items?q=Dragon%20Lore";
const REDLINE = "/items?q=Line%20in%20the%20sand";

/**
 * No skin gets a pattern tier in the TypeScript app: the tier lists are keyed by "Karambit | Fade"
 * while real names end in the wear. Names without it are served here, so the badges are recorded.
 */
const itemsGolden = JSON.parse(
  await readFile(join(PATHS.apiGoldens, "items.json"), "utf8"),
) as ApiGolden;
const tieredItems = JSON.stringify(itemsGolden.exchanges[0]?.response.body).replaceAll(
  /("name":"[^"]* \| [^"]*) \((?:Factory New|Minimal Wear|Field-Tested|Well-Worn|Battle-Scarred)\)"/g,
  '$1"',
);
const TIERED: Pick<ShotState, "path" | "api"> = {
  path: "/items",
  api: [{ path: /^\/api\/items$/, answer: { contentType: "application/json", body: tieredItems } }],
};

const ITEMS: readonly ShotState[] = [
  { name: "items-select-location", path: "/items", prepare: openSelect("Location") },
  { name: "items-select-type", path: "/items", prepare: openSelect("Type") },
  {
    name: "items-select-account",
    path: "/items",
    account: "all",
    prepare: openSelect("Filter by account"),
  },
  {
    name: "items-type-filtered",
    path: "/items",
    prepare: (page) => choose(page, "Type", /^Knives/),
  },
  { name: "items-search", path: "/items", prepare: search("redline") },
  { name: "items-search-long-names", path: "/items?q=charm" },
  { name: "items-search-graffiti", path: "/items?q=graffiti" },
  { name: "items-search-souvenir", path: DRAGON_LORE },
  { name: "items-search-empty", path: "/items", prepare: search("no such item") },
  { name: "items-highlights", path: "/items", prepare: click("Highlights only") },
  {
    name: "items-grid-highlights",
    path: "/items",
    view: "grid",
    prepare: click("Highlights only"),
  },
  { ...TIERED, name: "items-pattern-tiers", full: true, prepare: click("Highlights only") },
  { ...TIERED, name: "items-grid-pattern-tiers", view: "grid", prepare: click("Highlights only") },
  {
    ...TIERED,
    name: "items-inspect-pattern-tier",
    path: "/items?q=Fade",
    shows: "dialog",
    prepare: click(/^Inspect:/),
  },
  { name: "items-tiers-help", path: "/items", prepare: click("About highlights and tiers") },
  {
    name: "items-highlight-reasons",
    widths: [1440],
    path: "/items?q=Case%20Hardened",
    prepare: click(/^Highlights for/),
  },
  { name: "items-sorted-by-float", widths: [1440], path: "/items", prepare: click("Float") },
  { name: "items-inspect", shows: "dialog", path: REDLINE, prepare: click(/^Inspect:/) },
  {
    name: "items-inspect-souvenir",
    shows: "dialog",
    path: DRAGON_LORE,
    prepare: click(/^Inspect:/),
  },
  {
    name: "items-grid-inspect",
    shows: "dialog",
    path: "/items?q=Case%20Hardened",
    view: "grid",
    prepare: click(/^Inspect/),
  },
  {
    name: "items-note-editor",
    path: "/items?q=Leet%20Museo",
    async prepare(page) {
      await selectRows(page, 1);
      await click("Add note")(page);
      await page.getByRole("textbox", { name: "Item note" }).fill("Bought for the red playside");
    },
  },
  { name: "items-play-highlight", path: DRAGON_LORE, prepare: click(/^Play highlight/) },
  { name: "items-selection", path: "/items", prepare: (page) => selectRows(page, 3) },
  {
    name: "items-selection-destination",
    path: "/items",
    async prepare(page) {
      await selectRows(page, 2);
      await openSelect("Move to")(page);
    },
  },
  {
    name: "items-selection-confirm",
    path: "/items?q=Elite%20Build",
    async prepare(page) {
      await selectRows(page, 1);
      await choose(page, "Move to", /^Play skins/);
      await page.getByRole("button", { name: "Move", exact: true }).click();
    },
  },
  {
    name: "items-selection-mixed-accounts",
    path: "/items?q=chroma",
    account: "all",
    prepare: (page) => page.getByRole("checkbox", { name: "Select all rows" }).click(),
  },
  {
    name: "items-grid-selection",
    path: "/items",
    view: "grid",
    prepare: (page) => page.getByRole("checkbox", { name: "Select all items" }).click(),
  },
  {
    name: "items-keyboard-focus",
    path: "/items",
    widths: [1440],
    async prepare(page) {
      await page.getByRole("textbox", { name: "Search items" }).focus();
      await page.keyboard.press("Tab");
    },
  },
];

const RULES = [
  {
    id: "rule-1",
    targetUnitId: "40000000002",
    conditions: [{ kind: "category", value: "Container" }],
  },
  {
    id: "rule-2",
    targetUnitId: "40000000001",
    conditions: [
      { kind: "rarity", value: "Mil-Spec Grade" },
      { kind: "name", value: "Elite" },
    ],
  },
  { id: "rule-3", targetUnitId: "40000000003", conditions: [{ kind: "category", value: "Charm" }] },
  { id: "rule-4", targetUnitId: "49999999999", conditions: [{ kind: "name", value: "Agent" }] },
];

const STORAGE: readonly ShotState[] = [
  { name: "storage-full-unit", path: "/storage", prepare: click("Nearly full") },
  { name: "storage-empty-unit", path: "/storage", prepare: click("Empty unit") },
  { name: "storage-rename", path: "/storage", prepare: click("Rename storage unit") },
  {
    name: "storage-selection",
    path: "/storage",
    async prepare(page) {
      await selectRows(page, 2);
      await choose(page, "Move to", /^Cases & capsules/);
    },
  },
  { name: "organiser-no-rules", path: "/storage", prepare: click("Organise…") },
  {
    name: "organiser-plan",
    path: "/storage",
    rules: RULES.slice(0, 2),
    full: true,
    prepare: click("Organise…"),
  },
  {
    name: "organiser-problems",
    path: "/storage",
    rules: RULES,
    full: true,
    prepare: click("Organise…"),
  },
  {
    name: "organiser-confirm",
    path: "/storage",
    rules: RULES.slice(0, 2),
    async prepare(page) {
      await click("Organise…")(page);
      await settle(page);
      await click("Run plan…")(page);
    },
  },
  {
    name: "organiser-form-invalid",
    path: "/storage",
    async prepare(page) {
      await click("Organise…")(page);
      await click("Add condition")(page);
      await click("Add rule")(page);
    },
  },
];

const PAGES: readonly ShotState[] = [
  { name: "dashboard-range", path: "/", prepare: click("1M") },
  { name: "dashboard-series", path: "/", prepare: click("Storage units") },
  {
    name: "dashboard-breakdown-wear",
    path: "/",
    full: true,
    prepare: (page) => page.getByText("Wear", { exact: true }).first().click(),
  },
  {
    name: "dashboard-chart-hover",
    path: "/",
    widths: [1440],
    prepare: (page) => page.getByRole("img", { name: "Value over time" }).hover(),
  },
  ...["Souvenirs", "Capsules", "Trade-ups", "Drops"].map((kind): ShotState => ({
    name: `cases-${kind.toLowerCase()}`,
    path: "/cases",
    full: true,
    prepare: click(new RegExp(`^${kind}`)),
  })),
  { name: "terminals-activate", path: "/terminals", prepare: click("Activate…") },
  { name: "terminals-next-offer", path: "/terminals", prepare: click("Next offer…") },
  {
    name: "terminals-final-offer",
    path: "/terminals",
    full: true,
    fresh: true,
    themes: ["light"],
    async prepare(page) {
      for (let offer = 0; offer < 2; offer++) {
        await click("Next offer…")(page);
        await page.getByRole("checkbox", { name: "I understand I can't go back" }).click();
        await click("Show next offer")(page);
        await page.getByRole("dialog").waitFor({ state: "hidden" });
        await settle(page);
      }
    },
  },
  { name: "tradeup-odds", path: "/tradeup", full: true, prepare: click("Pick cheapest") },
  {
    name: "tradeup-partial",
    path: "/tradeup",
    async prepare(page) {
      await page
        .getByRole("checkbox", { name: /^AK-47 Elite Build/ })
        .first()
        .click();
    },
  },
  {
    name: "tradeup-covert",
    path: "/tradeup",
    full: true,
    async prepare(page) {
      await page.getByRole("radio", { name: "Covert" }).click();
      await settle(page);
      await click("Pick cheapest")(page);
    },
  },
  {
    name: "tradeup-no-skins",
    path: "/tradeup",
    account: ACCOUNTS.trade,
    prepare: (page) => page.getByRole("radio", { name: "Consumer" }).click(),
  },
  { name: "tradeup-finder-select", path: "/tradeup?view=finder", prepare: openSelect("StatTrak") },
  {
    name: "tradeup-finder-empty",
    path: "/tradeup?view=finder",
    prepare: (page) => choose(page, "StatTrak", "StatTrak only"),
  },
  {
    name: "tradeup-finder-open",
    path: "/tradeup?view=finder",
    full: true,
    prepare: click(/^Contract #1$/),
  },
  {
    name: "watchlist-search",
    path: "/watchlist",
    prepare: (page) => page.getByLabel("Search market items").first().fill("karambit"),
  },
  {
    name: "watchlist-search-empty",
    path: "/watchlist",
    prepare: (page) => page.getByLabel("Search market items").first().fill("no such item"),
  },
  {
    name: "watchlist-sorted",
    path: "/watchlist",
    widths: [1440],
    prepare: click("Change since added"),
  },
  {
    name: "settings-currency",
    path: "/settings?tab=pricing",
    prepare: openSelect("Display currency"),
  },
  {
    name: "settings-marketplace",
    path: "/settings?tab=pricing",
    prepare: openSelect("Default marketplace"),
  },
  { name: "settings-sort", path: "/settings?tab=items", prepare: openSelect("Default card sort") },
  {
    name: "settings-label",
    path: "/settings?tab=accounts",
    prepare: openSelect("Label for Parity Main"),
  },
  {
    name: "settings-remove-account",
    path: "/settings?tab=accounts",
    prepare: click("Remove Parity Main"),
  },
  { name: "settings-reset", path: "/settings?tab=data", prepare: click("Reset") },
  { name: "account-switcher", path: "/", prepare: openSelect("Account") },
  {
    name: "tooltip-sticker",
    path: "/items?q=Line%20in%20the%20sand",
    widths: [1440],
    shows: "tooltip",
    prepare: (page) =>
      page
        .getByRole("img", { name: /^Sticker/ })
        .first()
        .hover(),
  },
];

export const INTERACTION_STATES: readonly ShotState[] = [...ITEMS, ...STORAGE, ...PAGES].map(
  (state) => ({ themes: ["light", "dark"], widths: [1440, 390], ...state }),
);
