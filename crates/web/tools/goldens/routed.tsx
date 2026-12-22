import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
  RouterProvider,
} from "@tanstack/react-router";
import type { ReactElement, ReactNode } from "react";
import { routeTree } from "~/routeTree.gen";

const PATHS = ["/", "/items", "/storage", "/settings"];

/** Draws `ui` inside a router that is ready, at an address none of whose pages draw anything. */
export async function routed(ui: ReactNode, path = "/"): Promise<ReactElement> {
  const root = createRootRoute({ component: () => ui });
  const children = PATHS.map((to) =>
    createRoute({ getParentRoute: () => root, path: to, component: () => null }),
  );
  const router = createRouter({
    routeTree: root.addChildren(children),
    history: createMemoryHistory({ initialEntries: [path] }),
  });
  await router.load();
  return <RouterProvider router={router} />;
}

/** The whole app at `url`, with its real routes. */
export async function app(url: string): Promise<ReactElement> {
  const history = createMemoryHistory({ initialEntries: [url] });
  const router = createRouter({ routeTree, history });
  await router.load();
  return <RouterProvider router={router} />;
}
