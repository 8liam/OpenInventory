import { readFileSync } from "node:fs";
import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
  RouterProvider,
} from "@tanstack/react-router";
import type { ReactNode } from "react";
import { ExportItems } from "~/components/export-items/export-items.component";
import { ItemCell } from "~/components/item-cell/item-cell.component";
import { ItemGrid } from "~/components/item-grid/item-grid.component";
import { ItemGridCard } from "~/components/item-grid-card/item-grid-card.component";
import type { ItemGridCardProps } from "~/components/item-grid-card/item-grid-card.types";
import { ItemTable } from "~/components/item-table/item-table.component";
import { ItemTableSkeleton } from "~/components/item-table/item-table.skeleton";
import { TiersHelp } from "~/components/tiers-help/tiers-help.component";
import type { ItemView } from "~/lib/items/item.types";
import { itemRowKey } from "~/lib/items/item-key";
import { installFakeApi, STEAM_ID_A } from "~test/fake-api";
import type { GoldenCase, GoldenCases } from "./cases.types";

type SampleId = "plain" | "gem" | "looseCharm" | "activeTerminal" | "storedTerminal" | "bare";

// A sealed Terminal's Activate link listens to the live snapshot.
installFakeApi();

/** The Rust tests read the same file. */
const SAMPLES: Readonly<Record<SampleId, ItemView>> = JSON.parse(
  readFileSync("crates/web/tests/browser/items/samples.json", "utf8"),
);
const noop = () => {};

/** The samples under ids of their own, so they can share a list. */
const sample = (id: SampleId): ItemView => ({ ...SAMPLES[id], id });
const ITEMS = [sample("plain"), sample("gem"), sample("looseCharm"), sample("activeTerminal")];
const SELECTED = new Set([itemRowKey(sample("gem"))]);
const NAMES = new Map([[STEAM_ID_A, "Alpha"]]);
const SEALED: ItemView = {
  ...SAMPLES.activeTerminal,
  terminal: { isActive: false, expiresAt: null, isFinalOffer: false },
};

export async function routed(ui: ReactNode, path = "/"): Promise<GoldenCase> {
  const root = createRootRoute({ component: () => ui });
  const children = ["/", "/items", "/storage", "/terminals"].map((to) =>
    createRoute({ getParentRoute: () => root, path: to, component: () => null }),
  );
  const router = createRouter({
    routeTree: root.addChildren(children),
    history: createMemoryHistory({ initialEntries: [path] }),
  });
  await router.load();
  return { ui: <RouterProvider router={router} /> };
}

function card(id: SampleId, overrides: Partial<ItemGridCardProps> = {}): Promise<GoldenCase> {
  return routed(
    <ItemGridCard
      item={sample(id)}
      currency="USD"
      showLocation
      index={3}
      selectable={false}
      checked={false}
      checkboxVisible={false}
      tabIndex={-1}
      onToggle={noop}
      onFocus={noop}
      onKeyDown={noop}
      {...overrides}
    />,
  );
}

export const ITEM_LIST_CASES: GoldenCases = {
  "cell sealed terminal": await routed(<ItemCell item={SEALED} />),
  table: await routed(<ItemTable items={ITEMS} currency="USD" />),
  "table without location": await routed(
    <ItemTable items={ITEMS} currency="EUR" showLocation={false} />,
  ),
  "table of all accounts with a selection": await routed(
    <ItemTable
      items={ITEMS}
      currency="USD"
      accountNames={NAMES}
      selected={SELECTED}
      onSelectionChange={noop}
    />,
  ),
  "table skeleton": { ui: <ItemTableSkeleton showLocation={false} selectable /> },
  "table skeleton of all accounts": { ui: <ItemTableSkeleton showAccount selectable /> },
  card: await card("plain"),
  "card bare": await card("bare", { showLocation: false }),
  "card selectable": await card("plain", { selectable: true, tabIndex: 0 }),
  "card selected": await card("gem", {
    selectable: true,
    checked: true,
    checkboxVisible: true,
    accountName: "Alpha",
  }),
  "card of a charm": await card("looseCharm", { selectable: true, checkboxVisible: true }),
  "card of a terminal": await card("activeTerminal"),
  "card of a stored terminal": await card("storedTerminal", { showLocation: false }),
  grid: await routed(<ItemGrid items={ITEMS} currency="USD" />),
  "grid of all accounts with a selection": await routed(
    <ItemGrid
      items={ITEMS}
      currency="USD"
      accountNames={NAMES}
      selected={SELECTED}
      onSelectionChange={noop}
    />,
  ),
  "grid empty": { ui: <ItemGrid items={[]} currency="USD" /> },
  export: { ui: <ExportItems items={ITEMS} currency="USD" /> },
  "export of nothing": { ui: <ExportItems items={[]} currency="USD" /> },
  "tiers help": { ui: <TiersHelp /> },
  "tiers help open": {
    ui: <TiersHelp />,
    act: async (user, container) => {
      const trigger = container.querySelector("button");
      if (trigger) await user.click(trigger);
      // Its place depends on a layout, which happy-dom does not have.
      container.querySelector("section")?.removeAttribute("style");
    },
  },
};
