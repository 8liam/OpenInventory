/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test } from "node:test";
import { CONNECTION_PROBLEM } from "~/components/connection-problem/connection-problem.config";
import { COPY } from "~/lib/copy/copy.config";
import { SNAPSHOT_CONNECTION } from "~/lib/storage/storage.config";
import {
  accountState,
  appSnapshot,
  FakeEventSource,
  installFakeApi,
  STEAM_ID_A,
  type FakeApi,
} from "~test/fake-api";
import { renderWithRouter } from "~test/router";
import { act, screen } from "~test/ui";
import { AppShell } from "./app-shell.component";

// happy-dom cannot select an arbitrary-property class, so match it by hand.
const strips = () =>
  [...document.querySelectorAll("div")].filter((el) =>
    el.classList.contains("[-webkit-app-region:drag]"),
  ).length;

// The stream state is module-level, so these run in order: loading, failed, then connected.
describe("AppShell window drag strip", () => {
  let api: FakeApi;
  beforeEach(() => {
    api = installFakeApi();
  });
  afterEach(() => api.restore());

  test("the loading screen has one", async () => {
    await renderWithRouter(<AppShell />);
    assert.ok(screen.getByRole("status"));
    assert.equal(strips(), 1);
  });

  test("the connection problem screen has one", async () => {
    await renderWithRouter(<AppShell />);
    await act(async () => FakeEventSource.instances[0]?.fail());
    const copy = CONNECTION_PROBLEM.copy[SNAPSHOT_CONNECTION.disconnected];
    assert.ok(screen.getByRole("heading", { name: copy.title }));
    assert.equal(strips(), 1);
  });

  test("the sign-in screen has one", async () => {
    await renderWithRouter(<AppShell />);
    await api.push(appSnapshot([]));
    assert.ok(screen.getByRole("heading", { name: COPY.signIn.title }));
    assert.equal(strips(), 1);
  });

  test("the signed-in app has one", async () => {
    await renderWithRouter(<AppShell />);
    await api.push(appSnapshot([accountState(STEAM_ID_A)]));
    assert.ok(screen.getByRole("main"));
    assert.equal(strips(), 1);
  });
});
