/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test } from "node:test";
import type { ComponentType } from "react";
import { COPY } from "~/lib/copy/copy.config";
import type { StorageUnit } from "~/lib/storage/storage.types";
import { STORAGE_API } from "~/lib/storage/storage.config";
import {
  accountState,
  appSnapshot,
  installFakeApi,
  STEAM_ID_A,
  storageSnapshot,
  type FakeApi,
} from "~test/fake-api";
import { makeItem } from "~test/fixtures";
import { renderWithRouter } from "~test/router";
import { screen, setupUser, waitFor } from "~test/ui";

const items = ["u1", "u2"].map((unit) =>
  makeItem({ id: `i-${unit}`, locationId: unit, accountId: STEAM_ID_A }),
);

function snapshot(units: readonly StorageUnit[], revision: number, loadingUnits = false) {
  return appSnapshot([
    accountState(STEAM_ID_A, {
      snapshot: storageSnapshot({ units: [...units], revision, loadingUnits }),
    }),
  ]);
}

// A computed specifier keeps the route out of the test type project, which has no route tree.
const ROUTE_MODULE: string = "~/routes/storage";

async function renderPage() {
  const { Route } = (await import(ROUTE_MODULE)) as {
    readonly Route: { readonly options: { readonly component?: ComponentType } };
  };
  const Page = Route.options.component;
  assert.ok(Page);
  return renderWithRouter(<Page />, "/storage");
}

describe("Storage page", () => {
  let api: FakeApi;
  beforeEach(() => {
    api = installFakeApi();
  });
  afterEach(() => api.restore());

  test("a unit whose items have not arrived yet is pending, not empty", async () => {
    api.respond(STORAGE_API.items, () => ({ body: { items: [], currency: "USD" } }));
    await renderPage();
    const unit = { id: "u1", name: "Unit A", itemCount: 1, loaded: false };
    await api.push(snapshot([unit], 101, true));
    await waitFor(() => assert.ok(api.calls.length > 0));
    await api.push(snapshot([{ ...unit, loaded: true }], 102));
    assert.ok(screen.queryByText(COPY.storage.unitEmpty) === null);
  });

  test("a unit still empty after the refetch is shown as empty, not loading forever", async () => {
    api.respond(STORAGE_API.items, () => ({ body: { items: [], currency: "USD" } }));
    await renderPage();
    const unit = { id: "u1", name: "Unit A", itemCount: 1, loaded: true };
    await api.push(snapshot([unit], 151));
    await api.push(snapshot([unit], 152));
    await waitFor(() => assert.ok(screen.getByText(COPY.storage.unitEmpty)));
  });

  test("a failed refetch ends the loading state", async () => {
    let fail = false;
    api.respond(STORAGE_API.items, () =>
      fail ? { status: 400, body: { error: "no" } } : { body: { items: [], currency: "USD" } },
    );
    await renderPage();
    const unit = { id: "u1", name: "Unit A", itemCount: 1, loaded: true };
    await api.push(snapshot([unit], 171));
    await waitFor(() => assert.ok(screen.getByText(COPY.storage.unitEmpty)));
    fail = true;
    await api.push(snapshot([unit], 172));
    assert.ok(screen.queryByText(COPY.storage.unitEmpty) === null);
    await waitFor(() => assert.ok(screen.getByText(COPY.storage.unitEmpty)), { timeout: 3000 });
  });

  test("switching unit starts its contents at the top", async () => {
    api.respond(STORAGE_API.items, () => ({ body: { items, currency: "USD" } }));
    const { container } = await renderPage();
    await api.push(
      snapshot(
        [
          { id: "u1", name: "Unit A", itemCount: 1, loaded: true },
          { id: "u2", name: "Unit B", itemCount: 1, loaded: true },
        ],
        201,
      ),
    );
    await waitFor(() => assert.ok(container.querySelector('[role="rowgroup"]')));
    const scroller = () => container.querySelector('[role="rowgroup"]') as HTMLElement;
    scroller().scrollTop = 500;
    await setupUser().click(screen.getByRole("button", { name: "Unit B" }));
    assert.equal(scroller().scrollTop, 0);
  });
});
