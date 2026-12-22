import { readFileSync } from "node:fs";
import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
  RouterProvider,
} from "@tanstack/react-router";
import { act, fireEvent } from "@testing-library/react";
import type { ReactNode } from "react";
import { AccountName } from "~/components/account-name/account-name.component";
import { FloatBar } from "~/components/float-bar/float-bar.component";
import { HighlightDisclosure } from "~/components/highlight-disclosure/highlight-disclosure.component";
import { HighlightPlayer } from "~/components/highlight-player/highlight-player.component";
import { HoldingsTable } from "~/components/holdings-table/holdings-table.component";
import { HoldingsTableSkeleton } from "~/components/holdings-table/holdings-table.skeleton";
import { ItemCell } from "~/components/item-cell/item-cell.component";
import {
  ItemHighlights,
  ItemTierBadge,
} from "~/components/item-highlights/item-highlights.component";
import { ItemInspectCard } from "~/components/item-inspect-card/item-inspect-card.component";
import ItemInspectDialog from "~/components/item-inspect-dialog/item-inspect-dialog.component";
import { ItemInspectButton } from "~/components/item-inspect/item-inspect.component";
import { ItemLabel } from "~/components/item-label/item-label.component";
import { ItemNoteChip } from "~/components/item-note-chip/item-note-chip.component";
import { ItemSearch } from "~/components/item-search/item-search.component";
import { ItemThumb } from "~/components/item-thumb/item-thumb.component";
import type { ItemView } from "~/lib/items/item.types";
import type { GoldenCase, GoldenCases } from "./cases.types";

type SampleId =
  | "plain"
  | "lowFloat"
  | "gem"
  | "looseCharm"
  | "activeTerminal"
  | "storedTerminal"
  | "bare";

/** The Rust tests read the same file. */
const SAMPLES: Readonly<Record<SampleId, ItemView>> = JSON.parse(
  readFileSync("crates/web/tests/browser/items/samples.json", "utf8"),
);
const noop = () => {};
const extra = <span>extra</span>;

/** Draws `ui` on the dashboard's address, inside a router that is ready. */
export async function routed(ui: ReactNode): Promise<GoldenCase> {
  const root = createRootRoute({ component: () => ui });
  const paths = ["/", "/items", "/terminals"];
  const children = paths.map((path) =>
    createRoute({ getParentRoute: () => root, path, component: () => null }),
  );
  const router = createRouter({
    routeTree: root.addChildren(children),
    history: createMemoryHistory({ initialEntries: ["/"] }),
  });
  await router.load();
  return { ui: <RouterProvider router={router} /> };
}

async function on(container: HTMLElement, event: "load" | "error"): Promise<void> {
  const image = container.querySelector("img");
  if (image) await act(async () => void fireEvent[event](image));
}

export const ITEM_CASES: GoldenCases = {
  "account name": { ui: <AccountName name="Alpha" className="mt-1" /> },
  "thumb without an image": { ui: <ItemThumb imageUrl={null} rarityColor={null} size={40} /> },
  "thumb loading": { ui: <ItemThumb imageUrl="/a.png" rarityColor="#eb4b4b" size={40} /> },
  "thumb loaded": {
    ui: <ItemThumb imageUrl="/loaded.png" rarityColor="#eb4b4b" size={40} />,
    act: (_, container) => on(container, "load"),
  },
  "thumb failed": {
    ui: <ItemThumb imageUrl="/failed.png" rarityColor={null} size={40} />,
    act: (_, container) => on(container, "error"),
  },
  "thumb sized by its class": {
    ui: (
      <ItemThumb
        imageUrl={null}
        rarityColor="#eb4b4b"
        showRarityBar={false}
        className="h-24 w-full"
      />
    ),
  },
  "label full": {
    ui: (
      <ItemLabel
        name="AK-47 | Redline"
        imageUrl={null}
        rarityColor="#eb4b4b"
        size={32}
        customName="Old faithful"
        compactOnNarrow
      >
        {extra}
      </ItemLabel>
    ),
  },
  "label without a skin": {
    ui: (
      <ItemLabel
        name="Danger Zone Case"
        imageUrl={null}
        rarityColor={null}
        size={32}
        nameFit="single"
      />
    ),
  },
  "label wrapping": {
    ui: <ItemLabel name="A | B | C" imageUrl={null} rarityColor={null} size={32} nameFit="wrap" />,
  },
  "label on two lines": {
    ui: <ItemLabel name="A | B" imageUrl={null} rarityColor={null} size={32} nameFit="double" />,
  },
  "float bar": { ui: <FloatBar value={0.12} valueText="0.12, Minimal Wear" /> },
  "float bar with a range": {
    ui: <FloatBar value={1.7} minWear={0.06} maxWear={0.8} valueText="x" className="mt-1" />,
  },
  "note chip": { ui: <ItemNoteChip note="bought cheap" className="mt-1" /> },
  "note chip removable": { ui: <ItemNoteChip note="x" onRemove={noop} removing /> },
  "search empty": { ui: <ItemSearch value="" onChange={noop} /> },
  "search filled": { ui: <ItemSearch value="ak" onChange={noop} /> },
  "player closed": { ui: <HighlightPlayer videoUrl="/v.webm" title="Reel" /> },
  "player open": {
    ui: <HighlightPlayer videoUrl="/v.webm" title="Reel" />,
    act: async (user, container) => {
      const play = container.querySelector("button");
      if (play) await user.click(play);
    },
  },
  "highlights that fit": { ui: <ItemHighlights item={SAMPLES.gem}>{extra}</ItemHighlights> },
  "highlights counted": { ui: <ItemHighlights item={SAMPLES.gem} visible={1} /> },
  "highlights wrapped": { ui: <ItemHighlights item={SAMPLES.gem} wrap /> },
  "highlights of a plain item": { ui: <ItemHighlights item={SAMPLES.plain} /> },
  "highlights of a plain item with content": {
    ui: <ItemHighlights item={SAMPLES.plain}>{extra}</ItemHighlights>,
  },
  "tier badge": { ui: <ItemTierBadge item={SAMPLES.gem} className="absolute" /> },
  "tier badge decorative": { ui: <ItemTierBadge item={SAMPLES.gem} decorative /> },
  "disclosure tiered": { ui: <HighlightDisclosure item={SAMPLES.gem} showCount /> },
  "disclosure untiered": { ui: <HighlightDisclosure item={SAMPLES.lowFloat} /> },
  "disclosure panel": {
    ui: <HighlightDisclosure item={SAMPLES.gem} />,
    act: async (user, container) => {
      const trigger = container.querySelector("button");
      if (trigger) await user.click(trigger);
      // Its place depends on a layout, which happy-dom does not have.
      const panel = document.querySelector("body > section");
      panel?.removeAttribute("style");
    },
    portal: "body > section",
  },
  "cell full": await routed(
    <ItemCell item={SAMPLES.gem} account="Alpha" detail="Seed 661" currency="USD" />,
  ),
  "cell compact": await routed(
    <ItemCell item={SAMPLES.gem} compact nameFit="double" currency="USD" />,
  ),
  "cell compact plain": await routed(<ItemCell item={SAMPLES.plain} compact />),
  "cell plain": await routed(<ItemCell item={SAMPLES.plain} nameFit="single" />),
  "cell charm": await routed(<ItemCell item={SAMPLES.looseCharm} />),
  "cell active terminal": await routed(<ItemCell item={SAMPLES.activeTerminal} />),
  "cell stored terminal": await routed(<ItemCell item={SAMPLES.storedTerminal} />),
  "inspect button": { ui: <ItemInspectButton item={SAMPLES.gem} className="flex justify-end" /> },
  "inspect dialog": {
    ui: <ItemInspectDialog item={SAMPLES.plain} currency="USD" onClose={noop} />,
  },
  "inspect card full": { ui: <ItemInspectCard item={SAMPLES.gem} currency="USD" now={0} /> },
  "inspect card without prices": { ui: <ItemInspectCard item={SAMPLES.plain} now={0} /> },
  "inspect card bare": { ui: <ItemInspectCard item={SAMPLES.bare} currency="USD" now={0} /> },
  "holdings table": await routed(
    <HoldingsTable
      currency="USD"
      holdings={[
        {
          name: "Case A",
          imageUrl: null,
          rarityColor: null,
          count: 1300,
          unitPrice: 1.5,
          totalValue: 1950,
        },
        {
          name: "AK-47 | Redline",
          imageUrl: "/ak.png",
          rarityColor: "#eb4b4b",
          count: 1,
          unitPrice: 2,
          totalValue: 2,
        },
      ]}
    />,
  ),
  "holdings skeleton": { ui: <HoldingsTableSkeleton /> },
};
