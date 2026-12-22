import { readFileSync } from "node:fs";
import {
  type AnyRoute,
  createMemoryHistory,
  createRootRoute,
  createRouter,
  RouterProvider,
} from "@tanstack/react-router";
import { act } from "@testing-library/react";
import { type FakeApi, installFakeApi } from "~test/fake-api";
import type { GoldenCase } from "./cases.types";

/** Longer than the watchlist search waits for typing to pause. */
const SETTLE_MS = 350;
const SAMPLES = new URL("./pages.samples.json", import.meta.url);
const samples = JSON.parse(readFileSync(SAMPLES, "utf8")) as Readonly<Record<string, unknown>>;

/** What the server says to requests whose path starts with the key: the name of a sample. */
export type Replies = Readonly<Record<string, string>>;
/** A reply that never comes. */
export const NEVER = "never";
/** A server that fails with "boom". */
export const BROKEN = "broken";

export async function settle(): Promise<void> {
  await act(async () => {
    await new Promise((resolve) => setTimeout(resolve, SETTLE_MS));
  });
}

/** A server that answers with samples. */
export function server(replies: Replies): () => FakeApi {
  // The last one registered wins, so the longest prefix comes last.
  const prefixes = Object.keys(replies).toSorted((a, b) => a.length - b.length);
  return () => {
    const api = installFakeApi();
    const answer = globalThis.fetch;
    globalThis.fetch = ((path: string, init?: RequestInit) => {
      const prefix = prefixes.findLast((candidate) => path.startsWith(candidate));
      if (prefix !== undefined && replies[prefix] === NEVER) return new Promise(() => {});
      return answer(path, init);
    }) as typeof fetch;
    for (const prefix of prefixes) {
      const reply = replies[prefix] ?? "";
      if (reply !== BROKEN && reply !== NEVER && !(reply in samples))
        throw new Error(`no sample ${reply}`);
      api.respond(prefix, () =>
        reply === BROKEN ? { status: 400, body: { error: "boom" } } : { body: samples[reply] },
      );
    }
    return api;
  };
}

/** Records `ui`, or what `steps` make of it, once everything `replies` say has arrived. */
export function served(
  ui: GoldenCase["ui"],
  replies: Replies,
  steps?: GoldenCase["act"],
): GoldenCase {
  return {
    ui,
    api: server(replies),
    act: async (user, container) => {
      await settle();
      await steps?.(user, container);
      await settle();
    },
  };
}

/** A page by itself, without the app shell around it, at `path`. */
export function page(route: AnyRoute, path: string): GoldenCase["ui"] {
  const root = createRootRoute();
  const [pathname] = path.split("?");
  const routeTree = root.addChildren([
    route.update({ id: pathname, path: pathname, getParentRoute: () => root } as never),
  ]);
  const router = createRouter({
    routeTree,
    history: createMemoryHistory({ initialEntries: [path] }),
  });
  return <RouterProvider router={router} />;
}
