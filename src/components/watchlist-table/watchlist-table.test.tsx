/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test } from "node:test";
import { COPY } from "~/lib/copy/copy.config";
import { STORAGE_API } from "~/lib/storage/storage.config";
import type { WatchlistEntry } from "~/lib/watchlist/watchlist.types";
import { formatMoney, formatSignedMoney } from "~/utils/format";
import { installFakeApi, type FakeApi } from "~test/fake-api";
import { render, screen, setupUser, waitFor, within } from "~test/ui";
import { WatchlistTable } from "./watchlist-table.component";

const copy = COPY.watchlist;
const AK = "AK-47 | Redline (Field-Tested)";
const AWP = "AWP | Asiimov (Field-Tested)";
const M4 = "M4A4 | Howl (Field-Tested)";

function entry(overrides: Partial<WatchlistEntry> & Pick<WatchlistEntry, "marketHashName">) {
  return {
    imageUrl: null,
    rarityColor: null,
    price: 10,
    addedAt: 0,
    addedPrice: { price: 8, currency: "USD", marketplace: "steam" },
    ownedCount: 0,
    ...overrides,
  } satisfies WatchlistEntry;
}

const ENTRIES: readonly WatchlistEntry[] = [
  entry({ marketHashName: AK, price: 12, ownedCount: 2 }),
  entry({
    marketHashName: AWP,
    price: 50,
    addedPrice: { price: 60, currency: "USD", marketplace: "steam" },
  }),
  entry({
    marketHashName: M4,
    price: 30,
    addedPrice: { price: 20, currency: "EUR", marketplace: "steam" },
  }),
];

function rowNames(): string[] {
  return screen
    .getAllByRole("row")
    .slice(1)
    .map((row) => within(row).getAllByRole("gridcell")[0]?.textContent ?? "");
}

function rowFor(name: string): HTMLElement {
  const row = screen
    .getAllByRole("row")
    .find((r) => r.textContent?.includes(name.split(" | ")[1] ?? name));
  if (!row) throw new Error(`no row for ${name}`);
  return row;
}

describe("WatchlistTable", () => {
  let api: FakeApi;
  beforeEach(() => {
    api = installFakeApi();
  });
  afterEach(() => api.restore());

  function renderTable(onRemoved = (_name: string) => {}) {
    render(
      <WatchlistTable entries={ENTRIES} currency="USD" marketplace="steam" onRemoved={onRemoved} />,
    );
  }

  test("has the item, price, change and owned headers, sorted by price high to low", () => {
    renderTable();
    for (const header of [
      copy.columns.item,
      copy.columns.price,
      copy.columns.change,
      copy.columns.owned,
    ])
      assert.ok(screen.getByRole("columnheader", { name: new RegExp(header) }));
    const names = rowNames();
    assert.equal(names.length, 3);
    assert.ok(names[0]?.includes("Asiimov"));
    assert.ok(names[2]?.includes("Redline"));
    assert.ok(screen.getByText(formatMoney(50, "USD")));
  });

  test("shows the change since added when the scope matches", () => {
    renderTable();
    assert.ok(within(rowFor(AK)).getByText(formatSignedMoney(4, "USD")));
    assert.ok(within(rowFor(AWP)).getByText(formatSignedMoney(-10, "USD")));
  });

  test("a price added in another currency shows a dash with the reason", () => {
    renderTable();
    const reason = copy.changeOtherScope("EUR", COPY.settings.marketplaces.steam);
    const cell = within(rowFor(M4)).getByTitle(reason);
    assert.equal(cell.textContent?.includes(COPY.common.empty), true);
  });

  test("sorting by change puts the biggest gain first and unknown changes last", async () => {
    renderTable();
    await setupUser().click(
      within(screen.getByRole("columnheader", { name: new RegExp(copy.columns.change) })).getByRole(
        "button",
      ),
    );
    const names = rowNames();
    assert.ok(names[0]?.includes("Redline"));
    assert.ok(names[1]?.includes("Asiimov"));
    assert.ok(names[2]?.includes("Howl"));
  });

  test("remove posts the item and reports it", async () => {
    const removed: string[] = [];
    api.respond(STORAGE_API.watchlistRemove, () => ({ body: {} }));
    renderTable((name) => removed.push(name));
    await setupUser().click(screen.getByRole("button", { name: copy.removeAria(AK) }));
    await waitFor(() => assert.deepEqual(removed, [AK]));
    const post = api.calls.find((call) => call.path === STORAGE_API.watchlistRemove);
    assert.deepEqual(post?.body, { marketHashName: AK });
  });

  test("a removed item that comes back has a working remove button", async () => {
    api.respond(STORAGE_API.watchlistRemove, () => ({ body: {} }));
    const view = (entries: readonly WatchlistEntry[]) => (
      <WatchlistTable entries={entries} currency="USD" marketplace="steam" onRemoved={() => {}} />
    );
    const { rerender } = render(view(ENTRIES));
    await setupUser().click(screen.getByRole("button", { name: copy.removeAria(AK) }));
    const button = () =>
      screen.getByRole("button", { name: copy.removeAria(AK) }) as HTMLButtonElement;
    await waitFor(() => assert.equal(button().disabled, true));
    rerender(view(ENTRIES.filter((e) => e.marketHashName !== AK)));
    rerender(view(ENTRIES));
    await waitFor(() => assert.equal(button().disabled, false));
  });

  test("a failed remove shows the reason and re-enables the button", async () => {
    api.respond(STORAGE_API.watchlistRemove, () => ({
      status: 404,
      body: { error: "Not watched" },
    }));
    renderTable();
    const button = screen.getByRole("button", { name: copy.removeAria(AK) });
    await setupUser().click(button);
    const alert = await waitFor(() => screen.getByRole("alert"));
    assert.equal(alert.textContent, copy.removeFailed(AK, "Not watched"));
    assert.equal(
      (screen.getByRole("button", { name: copy.removeAria(AK) }) as HTMLButtonElement).disabled,
      false,
    );
  });
});
