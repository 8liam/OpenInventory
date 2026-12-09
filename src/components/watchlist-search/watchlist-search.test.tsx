/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test } from "node:test";
import { COPY } from "~/lib/copy/copy.config";
import { STORAGE_API } from "~/lib/storage/storage.config";
import type { WatchlistCatalogItem } from "~/lib/watchlist/watchlist.types";
import { formatMoney } from "~/utils/format";
import { installFakeApi, type FakeApi } from "~test/fake-api";
import { render, screen, setupUser, waitFor } from "~test/ui";
import { WatchlistSearch } from "./watchlist-search.component";

const copy = COPY.watchlist;
const AK = "AK-47 | Redline (Field-Tested)";
const AWP = "AWP | Asiimov (Field-Tested)";

function result(marketHashName: string, price: number | null): WatchlistCatalogItem {
  return { marketHashName, imageUrl: null, rarityColor: null, price };
}

function searchCalls(api: FakeApi) {
  return api.calls.filter((call) => call.path.startsWith(STORAGE_API.watchlistSearch));
}

describe("WatchlistSearch", () => {
  let api: FakeApi;
  beforeEach(() => {
    api = installFakeApi();
    api.respond(STORAGE_API.watchlistSearch, () => ({
      body: { results: [result(AK, 12.5), result(AWP, null)], currency: "USD" },
    }));
  });
  afterEach(() => api.restore());

  function renderSearch(
    watched: ReadonlySet<string> = new Set(),
    onAdded: (name: string) => void = () => {},
  ) {
    render(
      <WatchlistSearch currency="USD" marketplace="steam" watched={watched} onAdded={onAdded} />,
    );
    return screen.getByRole("searchbox", { name: copy.searchLabel });
  }

  test("asks for more characters and doesn't search below the minimum length", async () => {
    const input = renderSearch();
    await setupUser().type(input, "a");
    assert.ok(screen.getByText(copy.searchHint(2)));
    await new Promise((resolve) => setTimeout(resolve, 300));
    assert.equal(searchCalls(api).length, 0);
  });

  test("searches once typing pauses and lists results with prices", async () => {
    const input = renderSearch();
    await setupUser().type(input, "redline");
    await waitFor(() => assert.ok(screen.getByRole("list", { name: copy.resultsLabel })));
    const calls = searchCalls(api);
    assert.equal(calls.length, 1);
    const params = new URLSearchParams(calls[0]?.path.split("?")[1]);
    assert.equal(params.get("q"), "redline");
    assert.equal(params.get("currency"), "USD");
    assert.equal(params.get("marketplace"), "steam");
    assert.ok(screen.getByText(formatMoney(12.5, "USD")));
    assert.ok(screen.getByText(copy.noPrice));
  });

  test("already watched results show as added instead of an Add button", async () => {
    const input = renderSearch(new Set([AK]));
    await setupUser().type(input, "ak");
    await waitFor(() => assert.ok(screen.getByText(copy.added)));
    assert.equal(screen.queryByRole("button", { name: copy.addAria(AK) }), null);
    assert.ok(screen.getByRole("button", { name: copy.addAria(AWP) }));
  });

  test("Add posts the item in the current scope, then shows it as added", async () => {
    const added: string[] = [];
    api.respond(STORAGE_API.watchlistAdd, () => ({ body: {} }));
    const input = renderSearch(new Set(), (name) => added.push(name));
    const user = setupUser();
    await user.type(input, "awp");
    const button = await waitFor(() => screen.getByRole("button", { name: copy.addAria(AWP) }));
    await user.click(button);
    await waitFor(() => assert.deepEqual(added, [AWP]));
    const post = api.calls.find((call) => call.path === STORAGE_API.watchlistAdd);
    assert.deepEqual(post?.body, { marketHashName: AWP, currency: "USD", marketplace: "steam" });
    assert.equal(screen.queryByRole("button", { name: copy.addAria(AWP) }), null);
  });

  test("a failed add shows the server's reason inline and keeps the button", async () => {
    api.respond(STORAGE_API.watchlistAdd, () => ({
      status: 400,
      body: { error: "Watchlist full" },
    }));
    const input = renderSearch();
    const user = setupUser();
    await user.type(input, "awp");
    await user.click(await waitFor(() => screen.getByRole("button", { name: copy.addAria(AWP) })));
    const alert = await waitFor(() => screen.getByRole("alert"));
    assert.equal(alert.textContent, copy.addFailed(AWP, "Watchlist full"));
    assert.ok(screen.getByRole("button", { name: copy.addAria(AWP) }));
  });

  test("a failed search shows the error inline", async () => {
    api.respond(STORAGE_API.watchlistSearch, () => ({ status: 500, body: { error: "Boom" } }));
    const input = renderSearch();
    await setupUser().type(input, "redline");
    const alert = await waitFor(() => screen.getByRole("alert"));
    assert.equal(alert.textContent, copy.searchFailed("Boom"));
  });

  test("an item added then removed from the list can be added again", async () => {
    api.respond(STORAGE_API.watchlistAdd, () => ({ body: {} }));
    const view = (watched: ReadonlySet<string>) => (
      <WatchlistSearch currency="USD" marketplace="steam" watched={watched} onAdded={() => {}} />
    );
    const { rerender } = render(view(new Set()));
    const user = setupUser();
    await user.type(screen.getByRole("searchbox", { name: copy.searchLabel }), "awp");
    await user.click(await waitFor(() => screen.getByRole("button", { name: copy.addAria(AWP) })));
    await waitFor(() =>
      assert.equal(screen.queryByRole("button", { name: copy.addAria(AWP) }), null),
    );
    rerender(view(new Set([AWP])));
    rerender(view(new Set()));
    await waitFor(() => assert.ok(screen.getByRole("button", { name: copy.addAria(AWP) })));
  });

  test("announces how many results a search found", async () => {
    const input = renderSearch();
    await setupUser().type(input, "redline");
    await waitFor(() => assert.ok(screen.getByText(copy.resultCount(2))));
  });

  test("focus stays on the button when it flips to Added", async () => {
    api.respond(STORAGE_API.watchlistAdd, () => ({ body: {} }));
    const input = renderSearch();
    const user = setupUser();
    await user.type(input, "awp");
    await user.click(await waitFor(() => screen.getByRole("button", { name: copy.addAria(AWP) })));
    const added = await waitFor(() => screen.getByRole("button", { name: copy.addedAria(AWP) }));
    assert.equal(document.activeElement, added);
    assert.equal(added.getAttribute("aria-disabled"), "true");
  });

  test("an item added then removed before the list refetched doesn't stay Added", async () => {
    api.respond(STORAGE_API.watchlistAdd, () => ({ body: {} }));
    const view = (watched: ReadonlySet<string>) => (
      <WatchlistSearch currency="USD" marketplace="steam" watched={watched} onAdded={() => {}} />
    );
    const { rerender } = render(view(new Set()));
    const user = setupUser();
    await user.type(screen.getByRole("searchbox", { name: copy.searchLabel }), "awp");
    await user.click(await waitFor(() => screen.getByRole("button", { name: copy.addAria(AWP) })));
    await waitFor(() => assert.ok(screen.getByRole("button", { name: copy.addedAria(AWP) })));
    // The only refetch that lands already lacks the item, because it was removed meanwhile.
    rerender(view(new Set()));
    await waitFor(() => assert.ok(screen.getByRole("button", { name: copy.addAria(AWP) })));
  });

  test("Escape clears the query", async () => {
    const input = renderSearch();
    const user = setupUser();
    await user.type(input, "redline");
    await user.keyboard("{Escape}");
    assert.equal((input as HTMLInputElement).value, "");
  });
});
