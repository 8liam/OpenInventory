/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import {
  createMemoryHistory,
  createRouter,
  RouterProvider,
  type AnyRoute,
} from "@tanstack/react-router";
import { TRADEUP_FINDER_CONTROLS } from "~/components/tradeup-finder-controls/tradeup-finder-controls.config";
import { TRADEUP_DESIGN } from "~/lib/tradeup/tradeup-page.config";
import { accountState, appSnapshot, installFakeApi, STEAM_ID_A } from "~test/fake-api";
import { makeItem } from "~test/fixtures";
import { act, render, screen, setupUser, waitFor } from "~test/ui";
import { STORAGE_API } from "./storage.config";

// A computed specifier keeps the route tree out of the test type project.
const ROUTE_TREE_MODULE: string = "~/routeTree.gen";

let restore = () => {};
afterEach(() => restore());

test("changing the StatTrak filter hides the old contracts until new ones arrive", async () => {
  const api = installFakeApi();
  const fakeFetch = globalThis.fetch;
  // The second finder request never answers, so the page stays between the two filters.
  let finderRequests = 0;
  globalThis.fetch = (async (input: RequestInfo | URL, init?: RequestInit) => {
    if (
      (input instanceof Request ? input.url : input.toString()).startsWith(
        STORAGE_API.tradeUpFinder,
      ) &&
      ++finderRequests > 1
    )
      return new Promise<Response>(() => {});
    return fakeFetch(input, init);
  }) as typeof fetch;
  restore = api.restore;
  const contract = {
    inputIds: ["1"],
    inputs: [makeItem()],
    inputCost: 10,
    expectedValue: 12,
    profit: 2,
    odds: { ok: false, reason: "none" },
  };
  api.respond(STORAGE_API.tradeUpFinder, () => ({
    body: { results: [contract], currency: "USD", searched: 1 },
  }));
  api.respond(`${STORAGE_API.tradeUp}?`, () => ({ body: { ok: false, reason: "none" } }));

  const { routeTree } = (await import(ROUTE_TREE_MODULE)) as { readonly routeTree: AnyRoute };
  const router = createRouter({
    routeTree,
    history: createMemoryHistory({ initialEntries: ["/tradeup?view=finder"] }),
  });
  await router.load();
  await act(async () => {
    render(<RouterProvider router={router} />);
  });
  await api.push(appSnapshot([accountState(STEAM_ID_A)]));
  const row = new RegExp(`^${TRADEUP_DESIGN.contract} `);
  await waitFor(() => assert.ok(screen.getByRole("button", { name: row })));

  const user = setupUser();
  await user.click(screen.getByRole("combobox", { name: TRADEUP_FINDER_CONTROLS.statTrakLabel }));
  await user.click(
    screen.getByRole("option", { name: TRADEUP_FINDER_CONTROLS.statTrakOptions[2].label }),
  );
  assert.ok(screen.queryByRole("button", { name: row }) === null, "old contracts still listed");
});
