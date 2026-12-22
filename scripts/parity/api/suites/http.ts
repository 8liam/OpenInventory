/** The parts of the server that are not one endpoint: scenarios, streams, guards and static files. */
import { ACCOUNTS, PATHS } from "../../parity.config.ts";
import type { ApiStep, ApiSuite } from "../api.types.ts";

const { main, trade } = ACCOUNTS;
const JSON_TYPE = { "content-type": "application/json" } as const;
const get = (path: string, name = path): ApiStep => ({ name, path });

/** Scenarios whose only difference is the snapshot. */
const SNAPSHOTS = [
  "single-account",
  "no-accounts",
  "qr-pending",
  "qr-connecting",
  "login-error",
  "sync-error",
  "transfer-running",
  "plan-running",
  "transfer-failed",
  "transfer-done",
];
const snapshots = SNAPSHOTS.map((scenario): ApiSuite => ({
  name: `state-${scenario}`,
  scenario,
  steps: [get("/api/state")],
}));

const notReady = (scenario: string): ApiSuite => ({
  name: `state-${scenario}`,
  scenario,
  steps: [
    get("/api/state"),
    get(`/api/items?account=${main}`, "Items of an account that is not ready"),
    get("/api/items?account=all", "All accounts skips the one that is not ready"),
    get(`/api/cases?account=${main}`, "Cases of an account that is not ready"),
    get(`/api/tradeup?account=${main}`, "Trade-up of an account that is not ready"),
    {
      name: "A move on an account that is not ready",
      path: "/api/transfer",
      body: { accountId: main, from: "inventory", to: "40000000001", itemIds: ["1"] },
    },
    { name: "Reconnect", path: "/api/accounts/reconnect", body: { accountId: main } },
  ],
});

const loadingUnits: ApiSuite = {
  name: "state-loading-units",
  scenario: "loading-units",
  steps: [
    get("/api/state"),
    get(`/api/items?account=${main}`, "Only the unit that has loaded is listed"),
    get(`/api/dashboard?account=${main}`),
    {
      name: "A move out of a unit that has not loaded",
      path: "/api/transfer",
      body: { accountId: main, from: "40000000002", to: "inventory", itemIds: ["41000000672"] },
    },
  ],
};

const empty: ApiSuite = {
  name: "state-empty",
  scenario: "empty",
  steps: [
    get("/api/state"),
    get("/api/items?account=all"),
    get("/api/dashboard?account=all"),
    get("/api/watchlist"),
    get(`/api/cases?account=${ACCOUNTS.added}`),
  ],
};

const lazy: ApiSuite = {
  name: "lazy-account",
  scenario: "lazy-account",
  steps: [
    get("/api/state", "The second account is idle until something asks for it"),
    get(`/api/items?account=${trade}`),
    get("/api/state", "Then it is connected"),
  ],
};

const events: ApiSuite = {
  name: "events",
  scenario: "main",
  steps: [
    {
      name: "The first frame, one per change, then a keep-alive",
      path: "/api/events",
      headers: { "accept-encoding": "gzip" },
      stream: {
        then: [
          { path: "/api/accounts/label", body: { accountId: trade, label: "alt" } },
          { path: "/api/accounts/login", body: {} },
          {
            path: "/api/items/note",
            body: { accountId: main, id: "41000000119", note: "From another tab" },
          },
        ],
        keepAlive: true,
      },
    },
    { name: "POST is not a stream", path: "/api/events", body: {} },
  ],
};

const login = { path: "/api/accounts/login/cancel", rawBody: "{}" } as const;
const fromHost = (host: string): ApiStep => ({
  name: `Host: ${host}`,
  path: "/api/nothing-here",
  headers: { host },
});

const requests: ApiSuite = {
  name: "requests",
  scenario: "main",
  webDir: PATHS.staticSite,
  steps: [
    get("/healthz"),
    {
      name: "Health answers any method and host",
      method: "DELETE",
      path: "/healthz",
      headers: { host: "evil.example" },
    },
    { ...login, name: "No content type" },
    { ...login, name: "A form content type", headers: { "content-type": "text/plain" } },
    {
      ...login,
      name: "JSON with a charset",
      headers: { "content-type": "application/json; charset=utf-8" },
    },
    {
      ...login,
      name: "This site's own origin",
      headers: { ...JSON_TYPE, origin: "http://{host}" },
    },
    { ...login, name: "Another origin", headers: { ...JSON_TYPE, origin: "http://evil.example" } },
    { ...login, name: "Another port", headers: { ...JSON_TYPE, origin: "http://127.0.0.1:1" } },
    { ...login, name: "A null origin", headers: { ...JSON_TYPE, origin: "null" } },
    { ...login, name: "A body that is not JSON", headers: JSON_TYPE, rawBody: "{" },
    { name: "An empty body", method: "POST", path: login.path, headers: JSON_TYPE },
    { ...login, name: "A body of exactly the limit", headers: JSON_TYPE, padTo: 1_000_000 },
    { ...login, name: "A body one byte over the limit", headers: JSON_TYPE, padTo: 1_000_001 },
    { name: "A JSON array where an object belongs", path: "/api/transfer", body: [] },
    get("/api/nothing-here"),
    get("/api/transfer", "GET on a POST endpoint"),
    { name: "POST on a GET endpoint", path: "/api/state", body: {} },
    { name: "POST to an unknown endpoint", path: "/api/nothing-here", body: {} },
    { name: "PUT on an endpoint", method: "PUT", path: "/api/state" },
    { name: "HEAD on an endpoint", method: "HEAD", path: "/api/state" },
    { name: "POST to a page", path: "/items", body: {} },
    { name: "PUT to a page", method: "PUT", path: "/items" },
    { name: "OPTIONS on a page", method: "OPTIONS", path: "/" },
    get("/API/state", "Paths are case sensitive, so this is a page"),
    get("/api/state/", "A trailing slash is another path"),
    ...[
      "127.0.0.1:9",
      "[::1]:9",
      "192.168.1.20",
      "nas",
      "NAS:4174",
      "localhost",
      "app.localhost",
    ].map(fromHost),
    ...["box.local", "pc.home.arpa", "a.internal", "me.tail1234.ts.net", "ts.net"].map(fromHost),
    ...["evil.example", "notlocal", "evil-ts.net", "box.local.evil.example", "bad host"].map(
      fromHost,
    ),
  ],
};

const allowedHosts: ApiSuite = {
  name: "allowed-hosts",
  scenario: "main",
  env: { OPENINVENTORY_ALLOWED_HOSTS: "Box.example.com:8080, .example.org ,," },
  steps: [
    ...["box.example.com", "BOX.example.com:1", "sub.box.example.com"].map(fromHost),
    ...["example.org", "a.b.example.org", "badexample.org"].map(fromHost),
  ],
};

const basic = (credentials: string) => ({
  authorization: `Basic ${Buffer.from(credentials).toString("base64")}`,
});
const password: ApiSuite = {
  name: "password",
  scenario: "main",
  env: { OPENINVENTORY_PASSWORD: "p:ass wörd" },
  webDir: PATHS.staticSite,
  steps: [
    get("/healthz", "Health needs no password"),
    get("/api/state", "No credentials"),
    get("/", "No credentials on a page"),
    { name: "A wrong password", path: "/api/state", headers: basic("openinventory:nope") },
    {
      name: "Another scheme",
      path: "/api/state",
      headers: { authorization: "Bearer p:ass wörd".normalize("NFD").replace(/[^ -~]/g, "") },
    },
    { name: "No colon", path: "/api/state", headers: basic("p") },
    { name: "Any user with the password", path: "/api/state", headers: basic("me:p:ass wörd") },
    {
      name: "Any host is fine with a password",
      path: "/",
      headers: { ...basic(":p:ass wörd"), host: "evil.example" },
    },
    {
      name: "Credentials do not lift the origin check",
      path: "/api/accounts/login/cancel",
      body: {},
      headers: { ...basic(":p:ass wörd"), origin: "http://evil.example" },
    },
  ],
};

const GZIP = { "accept-encoding": "gzip" } as const;
const ASSET = "/assets/index-parity.js";
const encoded = (accept: string, path = ASSET): ApiStep => ({
  name: `${path} accepting "${accept}"`,
  path,
  headers: { "accept-encoding": accept },
});

const staticFiles: ApiSuite = {
  name: "static",
  scenario: "main",
  webDir: PATHS.staticSite,
  steps: [
    get("/"),
    get("/index.html"),
    get("/items?q=ak", "A route falls back to the shell"),
    get("/a/deeper/route"),
    get(ASSET),
    get("/assets/index-parity.css"),
    get("/assets", "A folder without an index"),
    get("/docs", "A folder with an index"),
    get("/docs/"),
    get("/icon.svg"),
    get("/site.webmanifest"),
    get("/data.bin", "An unknown extension"),
    get("/ROBOTS.TXT", "An upper-case extension"),
    get("/missing.js", "A missing file with an extension"),
    get("/assets/missing-abc123.js"),
    get("/../package.json", "Climbing out is resolved away"),
    get("/..%2f..%2fpackage.json", "An encoded climb is not decoded"),
    get("/%2e%2e/%2e%2e/etc/passwd"),
    get("/icon%2Esvg", "An encoded name is not decoded"),
    { name: "HEAD on a page", method: "HEAD", path: "/" },
    { name: "HEAD on a missing file", method: "HEAD", path: "/missing.js" },
    ...["gzip", "br, gzip;q=0.5", "*", "br", "gzip;q=0", "GZIP"].map((accept) => encoded(accept)),
    encoded("gzip", "/icon.svg"),
    { name: "A large JSON body, gzipped", path: `/api/items?account=${trade}`, headers: GZIP },
    { name: "A small JSON body stays plain", path: "/api/nothing-here", headers: GZIP },
  ],
};

const noCompression: ApiSuite = {
  name: "compression-off",
  scenario: "main",
  env: { OPENINVENTORY_COMPRESSION: "off" },
  webDir: PATHS.staticSite,
  steps: [
    { name: ASSET, path: ASSET, headers: GZIP },
    { name: "/api/state", path: "/api/state", headers: GZIP },
  ],
};

const noWebDir: ApiSuite = {
  name: "no-web-dir",
  scenario: "main",
  steps: [get("/"), { name: "HEAD /", method: "HEAD", path: "/" }],
};

const corruptScopes: ApiSuite = {
  name: "corrupt-price-scopes",
  scenario: "main",
  sql: "INSERT OR REPLACE INTO cache (key, value, fetched_at) VALUES ('pref:price-scopes', '{oops', 0)",
  steps: [get(`/api/dashboard?account=${trade}`, "A corrupt pref is reset, not fatal")],
};

export const HTTP_SUITES: readonly ApiSuite[] = [
  ...snapshots,
  notReady("connecting"),
  notReady("account-error"),
  loadingUnits,
  empty,
  lazy,
  events,
  requests,
  allowedHosts,
  password,
  staticFiles,
  noCompression,
  noWebDir,
  corruptScopes,
];
