/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test } from "node:test";
import { act, render, screen, waitFor } from "~test/ui";
import { useRemoteData } from "./storage.client";
import type { RemoteDataOptions } from "./storage.types";

type ProbeProps = { path: string; revision: number; options?: RemoteDataOptions };

function Probe({ path, revision, options }: ProbeProps) {
  const remote = useRemoteData<string>(path, revision, options);
  return <p>{remote.status === "ready" ? remote.data : remote.status}</p>;
}

function setVisibility(state: DocumentVisibilityState): void {
  Object.defineProperty(document, "visibilityState", { configurable: true, get: () => state });
  document.dispatchEvent(new Event("visibilitychange"));
}

describe("useRemoteData", () => {
  const realFetch = globalThis.fetch;
  let body = "v1";
  /** Paths whose responses never arrive until aborted. */
  const hanging = new Set<string>();

  beforeEach(() => {
    body = "v1";
    hanging.clear();
    globalThis.fetch = (async (input: RequestInfo | URL, init?: RequestInit) => {
      if (hanging.has(input instanceof Request ? input.url : input.toString()))
        return new Promise<Response>((_, reject) => {
          init?.signal?.addEventListener("abort", () => reject(new Error("aborted")));
        });
      return new Response(JSON.stringify(body));
    }) as typeof fetch;
  });
  afterEach(() => {
    globalThis.fetch = realFetch;
    setVisibility("visible");
  });

  test("a refetch cut off by hiding the page runs again when it returns", async () => {
    const view = render(<Probe path="/api/hidden" revision={1} />);
    await waitFor(() => assert.ok(screen.getByText("v1")));
    body = "v2";
    view.rerender(<Probe path="/api/hidden" revision={2} />);
    act(() => setVisibility("hidden"));
    act(() => setVisibility("visible"));
    await waitFor(() => assert.ok(screen.getByText("v2")));
  });

  test("the previous path's data lingers by default", async () => {
    const view = render(<Probe path="/api/linger?a=1" revision={1} />);
    await waitFor(() => assert.ok(screen.getByText("v1")));
    hanging.add("/api/linger?a=2");
    view.rerender(<Probe path="/api/linger?a=2" revision={1} />);
    assert.ok(screen.getByText("v1"));
  });

  test("keepPreviousPath false shows loading for another path, not for a refetch", async () => {
    const options = { keepPreviousPath: false };
    const view = render(<Probe path="/api/strict?a=1" revision={1} options={options} />);
    await waitFor(() => assert.ok(screen.getByText("v1")));
    view.rerender(<Probe path="/api/strict?a=1" revision={2} options={options} />);
    assert.ok(screen.getByText("v1"));
    hanging.add("/api/strict?a=2");
    view.rerender(<Probe path="/api/strict?a=2" revision={2} options={options} />);
    assert.ok(screen.getByText("loading"));
  });
});
