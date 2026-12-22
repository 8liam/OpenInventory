/** Every POST endpoint: success, each validation error, and what `/api/state` says afterwards. */
import { ACCOUNTS } from "../../parity.config.ts";
import type { ApiStep, ApiSuite } from "../api.types.ts";

const { main, trade, unknown } = ACCOUNTS;
const PLAY_SKINS = "40000000001";
const CASES = "40000000002";
const NEARLY_FULL = "40000000003";
const LOOSE = ["41000000224", "41000000231"];
const STORED = ["41000000588", "41000000595"];
const SEALED = "41000000007";
const ACTIVE = "41000000021";
const FINAL = "41000000028";
const RIFLE = "41000000119";

const post = (path: string, name: string, body: unknown): ApiStep => ({ name, path, body });
const get = (path: string, name = path): ApiStep => ({ name, path });
const state = (after: string) => get("/api/state", `State after ${after}`);

/** The account errors every state-changing endpoint shares. */
const badAccounts = (path: string, rest: object = {}): ApiStep[] => [
  post(path, "No account", { ...rest }),
  post(path, "A malformed account id", { ...rest, accountId: "42" }),
  post(path, "An account that isn't tracked", { ...rest, accountId: unknown }),
];

const accounts: ApiSuite = {
  name: "accounts",
  scenario: "main",
  steps: [
    get("/api/state"),
    ...badAccounts("/api/accounts/label", { label: "alt" }),
    post("/api/accounts/label", "An unknown label", { accountId: main, label: "smurf" }),
    post("/api/accounts/label", "No label at all", { accountId: main }),
    post("/api/accounts/label", "Set a label", { accountId: main, label: "alt" }),
    post("/api/accounts/label", "Clear a label", { accountId: trade, label: null }),
    state("changing both labels"),
    ...badAccounts("/api/accounts/connect"),
    post("/api/accounts/connect", "Connect", { accountId: trade }),
    ...badAccounts("/api/accounts/reconnect"),
    post("/api/accounts/reconnect", "Reconnect", { accountId: trade }),
    post("/api/accounts/login", "Start a QR sign-in", {}),
    state("starting a sign-in"),
    post("/api/accounts/login/cancel", "Cancel it", {}),
    state("cancelling it"),
    ...badAccounts("/api/accounts/remove"),
    post("/api/accounts/remove", "Remove", { accountId: trade }),
    state("removing the second account"),
    get(`/api/items?account=${trade}`, "The removed account is unknown"),
    post("/api/accounts/remove", "Remove the last account", { accountId: main }),
    state("removing the last account"),
    get("/api/items?account=all", "Items of all accounts when there are none"),
    get("/api/dashboard?account=all", "Dashboard of all accounts when there are none"),
  ],
};

const addAccount: ApiSuite = {
  name: "accounts-add",
  scenario: "add-account",
  steps: [
    post("/api/accounts/login", "A sign-in that is approved at once", {}),
    state("a new account signed in"),
    get("/api/items?account=76561198000000003"),
    post("/api/accounts/login", "The same account signs in again", {}),
    state("a known account signed in"),
  ],
};

const move = (name: string, body: object): ApiStep =>
  post("/api/transfer", name, { accountId: main, from: "inventory", to: PLAY_SKINS, ...body });

const transfer: ApiSuite = {
  name: "transfer",
  scenario: "main",
  steps: [
    ...badAccounts("/api/transfer", { from: "inventory", to: PLAY_SKINS, itemIds: LOOSE }),
    move("No items field", {}),
    move("Items that are not a list", { itemIds: RIFLE }),
    move("An item id that is not a number", { itemIds: ["abc"] }),
    move("Item ids given as numbers", { itemIds: [41000000224] }),
    move("An id of 21 digits", { itemIds: ["1".repeat(21)] }),
    move("A source that is not an id", { from: "shelf", itemIds: LOOSE }),
    move("An empty list", { itemIds: [] }),
    move("More than a thousand items", {
      itemIds: Array.from({ length: 1001 }, (_, index) => String(index + 1)),
    }),
    move("Source and destination the same", { to: "inventory", itemIds: LOOSE }),
    move("An unknown storage unit", { to: "40000000099", itemIds: LOOSE }),
    move("Items that are not in the source", { itemIds: STORED }),
    move("More items than the unit has room for", { to: NEARLY_FULL, itemIds: LOOSE }),
    move("Move two items, one listed twice", { itemIds: [...LOOSE, LOOSE[0]] }),
    state("starting a move"),
    move("A second move while one runs", { itemIds: LOOSE }),
    ...badAccounts("/api/transfer/cancel"),
    post("/api/transfer/cancel", "Cancel", { accountId: main }),
    state("cancelling the move"),
    ...badAccounts("/api/transfer/dismiss"),
    post("/api/transfer/dismiss", "Dismiss the result", { accountId: main }),
    state("dismissing the result"),
    post("/api/transfer/dismiss", "Dismiss when there is nothing to dismiss", { accountId: main }),
    post("/api/transfer/cancel", "Cancel when nothing runs", { accountId: main }),
    move("Unit to inventory", { from: PLAY_SKINS, to: "inventory", itemIds: STORED }),
    state("starting a move out of a unit"),
  ],
};

const plan = (name: string, steps: unknown): ApiStep =>
  post("/api/transfer/plan", name, { accountId: main, steps });
const goodStep = { from: PLAY_SKINS, to: CASES, itemIds: STORED };

const transferPlan: ApiSuite = {
  name: "transfer-plan",
  scenario: "main",
  steps: [
    ...badAccounts("/api/transfer/plan", { steps: [goodStep] }),
    plan("No steps field", undefined),
    plan("No steps", []),
    plan("A step without items", [{ ...goodStep, itemIds: [] }]),
    plan("A step with a bad item id", [{ ...goodStep, itemIds: ["abc"] }]),
    plan("A step with a bad source", [{ ...goodStep, from: "shelf" }]),
    plan(
      "Too many steps",
      Array.from({ length: 501 }, () => goodStep),
    ),
    plan("A first step to an unknown unit", [{ ...goodStep, to: "40000000099" }]),
    plan("A first step that has gone stale", [{ ...goodStep, itemIds: LOOSE }]),
    plan("Run two steps", [goodStep, { from: "inventory", to: PLAY_SKINS, itemIds: LOOSE }]),
    state("starting a plan"),
    plan("A second plan while one runs", [goodStep]),
  ],
};

const rename = (name: string, body: object): ApiStep =>
  post("/api/units/rename", name, { accountId: main, id: PLAY_SKINS, ...body });

const units: ApiSuite = {
  name: "units",
  scenario: "main",
  steps: [
    ...badAccounts("/api/units/rename", { id: PLAY_SKINS, name: "New" }),
    rename("No name", {}),
    rename("A bad id", { id: "abc", name: "New" }),
    rename("A blank name", { name: "   " }),
    rename("A name of 21 characters", { name: "a".repeat(21) }),
    rename("A name with a control character", { name: "a\u0007b" }),
    rename("An unknown unit", { id: "40000000099", name: "New" }),
    rename("Rename, trimmed", { name: "  Best skins ★  " }),
    rename("Twenty characters exactly", { id: CASES, name: "abcdefghij0123456789" }),
    state("renaming two units"),
    get(`/api/items?account=${main}`, "Items show the new unit names"),
  ],
};

const note = (name: string, body: object): ApiStep =>
  post("/api/items/note", name, { accountId: main, id: RIFLE, ...body });

const notes: ApiSuite = {
  name: "notes",
  scenario: "main",
  steps: [
    ...badAccounts("/api/items/note", { id: RIFLE, note: "Hi" }),
    note("No note", {}),
    note("The inventory is not an item", { id: "inventory", note: "Hi" }),
    note("A note of 281 characters", { note: "a".repeat(281) }),
    note("A note with a control character", { note: "a\u0000b" }),
    note("Set a note with a line break and a tab", { note: "  First\n\tsecond ✓  " }),
    note("A note on an item that is gone", { id: "1", note: "Kept anyway" }),
    get(`/api/items?account=${main}`, "Items carry the note"),
    note("A blank note deletes it", { note: "  " }),
    get(`/api/items?account=${main}`, "Items without the note"),
    state("four notes (each success bumps the account revision)"),
  ],
};

const terminal = (path: string, name: string, id: unknown, query = ""): ApiStep =>
  post(`/api/terminals/${path}${query}`, name, { accountId: main, id });

const terminals: ApiSuite = {
  name: "terminals",
  scenario: "main",
  steps: [
    ...badAccounts("/api/terminals/activate", { id: SEALED }),
    terminal("activate", "A bad id", "abc"),
    terminal("activate", "Not a Terminal", RIFLE),
    terminal("activate", "Not in the inventory", "1"),
    terminal("activate", "Already active", ACTIVE),
    terminal("activate", "Activate", SEALED),
    get(`/api/items?account=${main}`, "The Terminal is active in the inventory"),
    terminal("offer", "A Terminal that has made no offer", SEALED),
    terminal("next-offer", "The next offer when there is none", SEALED),
    ...badAccounts("/api/terminals/offer", { id: ACTIVE }),
    terminal("offer", "Not an active Terminal", "41000000014"),
    terminal("offer", "A bad currency", ACTIVE, "?currency=usd"),
    terminal("offer", "A bad marketplace", ACTIVE, "?marketplace=nowhere"),
    terminal("offer", "The current offer", ACTIVE),
    terminal("offer", "In another currency", ACTIVE, "?currency=EUR&marketplace=csfloat"),
    terminal("next-offer", "Not an active Terminal, next offer", RIFLE),
    terminal("next-offer", "The next offer", ACTIVE),
    terminal("next-offer", "The final offer", ACTIVE),
    terminal("next-offer", "Nothing after the final offer", ACTIVE),
    terminal("offer", "A Terminal that starts at its final offer", FINAL),
    terminal("next-offer", "Nothing after that one either", FINAL),
    state("the offers"),
  ],
};

const REDLINE = "AK-47 | Redline (Minimal Wear)";
const UNPRICED = "★ Moto Gloves | Polygon (Field-Tested)";
const LISTED = "M4A4 | Howl (Factory New)";
const watch = (name: string, body: object): ApiStep =>
  post("/api/watchlist/add", name, {
    marketHashName: REDLINE,
    currency: "USD",
    marketplace: "buff163",
    ...body,
  });
const unwatch = (name: string, body: unknown): ApiStep => post("/api/watchlist/remove", name, body);

const watchlistWrites: ApiSuite = {
  name: "watchlist-writes",
  scenario: "main",
  steps: [
    watch("No item name", { marketHashName: undefined }),
    watch("An empty name", { marketHashName: "" }),
    watch("A name with outer spaces", { marketHashName: ` ${REDLINE}` }),
    watch("A name of 201 characters", { marketHashName: "a".repeat(201) }),
    watch("A bad currency", { currency: "usd" }),
    watch("A bad marketplace", { marketplace: "nowhere" }),
    watch("An item that is not in the catalog", { marketHashName: "Not an item" }),
    watch("A currency with no exchange rate", { currency: "XXX" }),
    watch("Add", {}),
    watch("Add an item that has no price", { marketHashName: UNPRICED }),
    watch("Add an item that is already listed", { marketHashName: LISTED, currency: "EUR" }),
    get("/api/watchlist"),
    unwatch("A bad name", { marketHashName: "" }),
    unwatch("A body that is not an object", null),
    unwatch("Remove", { marketHashName: REDLINE }),
    unwatch("Remove an item that is not listed", { marketHashName: REDLINE }),
    get("/api/watchlist", "/api/watchlist after removing"),
  ],
};

const watchlistFull: ApiSuite = {
  name: "watchlist-full",
  scenario: "main",
  sql: `WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 192)
    INSERT INTO watchlist SELECT 'Filler ' || i, 1780000000000 + i, NULL, NULL, NULL FROM n`,
  steps: [
    watch("The watchlist is full", {}),
    watch("A listed item is still fine", { marketHashName: LISTED }),
    unwatch("Make room", { marketHashName: "Filler 1" }),
    watch("And add it", {}),
  ],
};

const refresh: ApiSuite = {
  name: "refresh",
  scenario: "main",
  steps: [
    ...badAccounts("/api/refresh"),
    post("/api/refresh?currency=usd", "A bad currency", { accountId: main }),
    post("/api/refresh?currency=XXX", "No rate for the currency", { accountId: main }),
    post("/api/refresh", "Refresh prices from the feed", { accountId: main }),
    state("a refresh"),
    get(`/api/items?account=${trade}`, "Items at refreshed prices"),
    ...badAccounts("/api/cases/sync"),
    post("/api/cases/sync", "Start a history sync", { accountId: main }),
    get(`/api/cases?account=${main}`, "The sync failed: the fixture has no Steam Community"),
  ],
};

export const WRITE_SUITES: readonly ApiSuite[] = [
  accounts,
  addAccount,
  transfer,
  transferPlan,
  units,
  notes,
  terminals,
  watchlistWrites,
  watchlistFull,
  refresh,
];
