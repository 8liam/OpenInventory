/** Every GET endpoint with its query variants and errors. None of these change anything on screen. */
import { ACCOUNTS } from "../../parity.config.ts";
import type { ApiStep, ApiSuite } from "../api.types.ts";

const { main, trade, unknown } = ACCOUNTS;
const MARKETPLACES = ["skinport", "steam", "csfloat", "csmoney", "youpin", "lisskins"];
const RARITIES = ["common", "uncommon", "rare", "mythical", "legendary", "ancient"];
const rarityId = (rarity: string) => `rarity_${rarity}_weapon`;

const get = (path: string, name = path): ApiStep => ({ name, path });

/** The errors every price-scoped view shares. */
function scopeErrors(path: string): ApiStep[] {
  return [
    get(`${path}currency=usd`),
    get(`${path}currency=DOLLAR`),
    get(`${path}currency=XXX`, `${path}currency=XXX (well formed, but there is no rate for it)`),
    get(`${path}marketplace=nowhere`),
  ];
}

function accountErrors(path: string): ApiStep[] {
  return [get(path), get(`${path}?account=123`), get(`${path}?account=${unknown}`)];
}

const items: ApiSuite = {
  name: "items",
  scenario: "main",
  steps: [
    get(`/api/items?account=${main}`),
    get(`/api/items?account=${trade}`),
    get(`/api/items?account=all`),
    get(`/api/items?account=${main}&currency=EUR&marketplace=csfloat`),
    ...MARKETPLACES.map((market) => get(`/api/items?account=${trade}&marketplace=${market}`)),
    get(`/api/items?account=${trade}&currency=JPY`),
    ...accountErrors("/api/items"),
    ...scopeErrors(`/api/items?account=${trade}&`),
  ],
};

const dashboard: ApiSuite = {
  name: "dashboard",
  scenario: "main",
  steps: [
    get(`/api/dashboard?account=${main}`),
    get(`/api/dashboard?account=${trade}`),
    get(`/api/dashboard?account=all`),
    get(`/api/dashboard?account=${main}&marketplace=skinport`),
    get(`/api/dashboard?account=${main}&currency=EUR&marketplace=csfloat`),
    get(
      `/api/dashboard?account=${main}&currency=EUR&marketplace=csfloat`,
      "The same scope again: the first request recorded a value snapshot",
    ),
    ...accountErrors("/api/dashboard"),
    ...scopeErrors(`/api/dashboard?account=${trade}&`),
  ],
};

const cases: ApiSuite = {
  name: "cases",
  scenario: "main",
  steps: [
    ...["case", "souvenir", "capsule", "tradeUp", "drop"].map((kind) =>
      get(`/api/cases?account=${main}&kind=${kind}`),
    ),
    get(`/api/cases?account=${main}`),
    get(`/api/cases?account=${main}&kind=knife`),
    get(`/api/cases?account=all`),
    ...accountErrors("/api/cases"),
    get(`/api/cases?account=${trade}`, "An account with no history starts a sync"),
  ],
};

const watchlist: ApiSuite = {
  name: "watchlist",
  scenario: "main",
  steps: [
    get("/api/watchlist"),
    get("/api/watchlist?currency=EUR&marketplace=csfloat"),
    ...scopeErrors("/api/watchlist?"),
    get("/api/watchlist/search"),
    get("/api/watchlist/search?q=a"),
    get("/api/watchlist/search?q=redline"),
    get("/api/watchlist/search?q=%20AK%20%20redline%20"),
    get("/api/watchlist/search?q=sticker&currency=EUR&marketplace=csfloat"),
    get("/api/watchlist/search?q=stattrak%20awp"),
    get("/api/watchlist/search?q=%E2%98%85%20karambit"),
    get("/api/watchlist/search?q=no-such-item"),
    get(`/api/watchlist/search?q=${"a".repeat(101)}`),
    ...scopeErrors("/api/watchlist/search?q=redline&"),
  ],
};

const ELITE_BUILD = ["41000000224", "41000000231", "41000000238", "41000000245"];
const odds = (ids: readonly string[], rarity: string, name: string): ApiStep =>
  get(`/api/tradeup/odds?account=${main}&rarity=${rarityId(rarity)}&ids=${ids.join(",")}`, name);

const tradeup: ApiSuite = {
  name: "tradeup",
  scenario: "main",
  steps: [
    ...RARITIES.map((rarity) => get(`/api/tradeup?account=${main}&rarity=${rarityId(rarity)}`)),
    get(`/api/tradeup?account=${main}`),
    get(`/api/tradeup?account=${main}&rarity=rarity_contraband_weapon`),
    get(`/api/tradeup?account=all&rarity=${rarityId("rare")}`),
    ...accountErrors("/api/tradeup"),
    ...scopeErrors(`/api/tradeup?account=${main}&`),
    odds([], "rare", "Odds with nothing selected"),
    odds(ELITE_BUILD, "rare", "Odds for four skins of one collection"),
    odds([...ELITE_BUILD, "41000000266", "41000000294"], "rare", "Odds across collections"),
    odds(["41000000315", "41000000322"], "rare", "StatTrak inputs"),
    odds(["41000000224", "41000000315"], "rare", "StatTrak mixed with normal"),
    odds(["41000000224", "41000000119"], "rare", "An input that is not of this rarity"),
    odds(["41000000336"], "rare", "An unpriced input"),
    odds(["41000000588", "41000000595"], "rare", "Inputs inside a storage unit"),
    odds(
      Array.from({ length: 11 }, (_, index) => String(index)),
      "rare",
      "Too many inputs",
    ),
    odds(["41000000119"], "contraband", "Odds for a rarity that has no next tier"),
    odds(["41000000196", "41000000189"], "ancient", "Covert inputs yield knives and gloves"),
    odds(["41000000161"], "ancient", "A Covert skin that comes from no case"),
    odds(["41000000168"], "ancient", "One Covert input"),
    ...RARITIES.map((rarity) =>
      get(`/api/tradeup/find?account=${main}&rarity=${rarityId(rarity)}&includeStorage=true`),
    ),
    ...["all", "normal", "stattrak", "nonsense"].map((filter) =>
      get(`/api/tradeup/find?account=${main}&rarity=${rarityId("rare")}&statTrak=${filter}`),
    ),
    get(`/api/tradeup/find?account=${main}&rarity=rarity_contraband_weapon`),
    ...accountErrors("/api/tradeup/find"),
  ],
};

export const READ_SUITES: readonly ApiSuite[] = [items, dashboard, cases, watchlist, tradeup];
