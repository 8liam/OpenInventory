// Records what TanStack Router does with this app's URLs, for the Rust router's tests.
// Run from the repository root, with its node_modules installed:
//   node --import ./test/setup/register.ts crates/web/tools/goldens/router.tsx
import { writeFileSync } from "node:fs";
import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
  defaultParseSearch,
  defaultStringifySearch,
  Link,
  Outlet,
  RouterProvider,
} from "@tanstack/react-router";
import { act, cleanup, render } from "@testing-library/react";
import { parseSettingsTab } from "~/lib/settings/settings-tabs";

const OUT = "fixtures/golden/web/router.json";

type Search = Record<string, unknown>;
// The validators are the ones in src/routes/{items,tradeup,settings}.tsx, which cannot be imported
// without the pages around them.
const ROUTES: readonly { readonly path: string; readonly validateSearch?: (s: Search) => Search }[] =
  [
    { path: "/" },
    {
      path: "/items",
      validateSearch: (search) =>
        typeof search.q === "string" && search.q !== "" ? { q: search.q } : {},
    },
    { path: "/storage" },
    { path: "/cases" },
    { path: "/terminals" },
    {
      path: "/tradeup",
      validateSearch: (search) => ({ view: search.view === "finder" ? "finder" : "tradeup" }),
    },
    { path: "/watchlist" },
    {
      path: "/settings",
      validateSearch: (search) => {
        const tab = parseSettingsTab(search.tab);
        return tab ? { tab } : {};
      },
    },
  ];

const LINKS = [
  { to: "/", exact: true },
  { to: "/items", exact: false },
  { to: "/items", exact: false, search: { q: "123" } },
  { to: "/tradeup", exact: false },
  { to: "/settings", exact: false, className: "nav" },
] as const;

const URLS = [
  "/",
  "/?x=1",
  "/items",
  "/items/",
  "/ITEMS",
  "/items/deeper",
  "/items-old",
  "/items?q=ak",
  "/items?q=",
  "/items?q=123",
  "/items?q=%22123%22",
  "/items?q=true",
  "/items?q=AK-47+%7C+Redline",
  "/items?q=a&q=b",
  "/items?q=ak&other=1.0#frag",
  "/tradeup",
  "/tradeup?view=finder",
  "/tradeup?view=nope",
  "/tradeup?keep=me",
  "/settings",
  "/settings?tab=pricing",
  "/settings?tab=nope",
  "/nowhere",
];

const SEARCH_STRINGS = [
  "", "?", "?a=1", "?a=1.50", "?a=-2", "?a=01", "?a=1e3", "?a=true", "?a=false", "?a=null",
  "?a=nulls", "?a=%7B%22b%22%3A1%7D", "?a=%5B1%2C2%5D", "?a=%22x%22", "?a=%20x", "?a=&b", "?a=1&a=2",
  "?a=x&a=1.0&a=true", "?a=%E2%98%85+Karambit", "?a=1%2B1", "?a=%zz", "?a=12345678901234567890",
  "?a=1e21", "?a=0.0000001",
];

const SEARCH_VALUES: readonly Search[] = [
  {}, { q: "ak" }, { q: "123" }, { q: "true" }, { q: "null" }, { q: "" }, { q: " 1" }, { q: "x y&z" },
  { q: '"quoted"' }, { q: "[1" }, { q: "★ Bayonet | 100%" }, { n: 1.5, b: false, z: null },
  { o: { a: [1, "2"] } }, { q: "*-._~!'()" },
];

function makeRouter(url: string) {
  const root = createRootRoute({
    component: () => (
      <>
      <main>
        <Outlet />
      </main>
      <nav>
        {LINKS.map(({ exact, ...link }, index) => (
          <Link key={index} {...link} activeOptions={{ exact }}>
            link
          </Link>
        ))}
      </nav>
      </>
    ),
  });
  const children = ROUTES.map((route) =>
    createRoute({ getParentRoute: () => root, component: () => route.path, ...route }),
  );
  return createRouter({
    routeTree: root.addChildren(children),
    history: createMemoryHistory({ initialEntries: [url] }),
  });
}

async function visit(url: string) {
  const router = makeRouter(url);
  await router.load();
  await act(async () => {
    render(<RouterProvider router={router} />);
  });
  const shown = document.querySelector("main")?.textContent;
  const leaf = router.state.matches.at(-1);
  const result = {
    url,
    href: router.history.location.href,
    // Each page draws its own path; an unknown one gets the router's "Not Found".
    route: ROUTES.find(({ path }) => path === shown)?.path ?? null,
    search: leaf?.search ?? {},
    links: document.querySelector("nav")?.innerHTML ?? "",
  };
  cleanup();
  return result;
}

const visits = [];
for (const url of URLS) visits.push(await visit(url));

const golden = {
  parse: SEARCH_STRINGS.map((text) => ({ text, search: defaultParseSearch(text) })),
  stringify: SEARCH_VALUES.map((search) => ({ search, text: defaultStringifySearch(search) })),
  visits,
};
writeFileSync(OUT, `${JSON.stringify(golden, null, 2)}\n`);
console.log(`wrote ${OUT}`);
process.exit(0);
