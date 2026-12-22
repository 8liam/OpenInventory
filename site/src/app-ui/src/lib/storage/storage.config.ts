export const STORAGE_API = {
  refresh: "/api/refresh",
  items: "/api/items",
  dashboard: "/api/dashboard",
  cases: "/api/cases",
  casesSync: "/api/cases/sync",
  state: "/api/state",
  events: "/api/events",
  accounts: "/api/accounts",
  accountLogin: "/api/accounts/login",
  accountLoginCancel: "/api/accounts/login/cancel",
  accountRemove: "/api/accounts/remove",
  accountLabel: "/api/accounts/label",
  accountConnect: "/api/accounts/connect",
  accountReconnect: "/api/accounts/reconnect",
  tradeUp: "/api/tradeup",
  tradeUpOdds: "/api/tradeup/odds",
  tradeUpFinder: "/api/tradeup/find",
  transfer: "/api/transfer",
  transferPlan: "/api/transfer/plan",
  transferCancel: "/api/transfer/cancel",
  transferDismiss: "/api/transfer/dismiss",
  renameUnit: "/api/units/rename",
  itemNote: "/api/items/note",
  activateTerminal: "/api/terminals/activate",
  terminalOffer: "/api/terminals/offer",
  terminalNextOffer: "/api/terminals/next-offer",
  watchlist: "/api/watchlist",
  watchlistSearch: "/api/watchlist/search",
  watchlistAdd: "/api/watchlist/add",
  watchlistRemove: "/api/watchlist/remove",
} as const;

/** Wire values of the finder's StatTrak filter (`statTrak=` on the finder request). */
export const TRADE_UP_STATTRAK_FILTER = {
  all: "all",
  normal: "normal",
  statTrak: "stattrak",
} as const;

export const TRADE_UP_FINDER = {
  statTrakFilters: [
    TRADE_UP_STATTRAK_FILTER.all,
    TRADE_UP_STATTRAK_FILTER.normal,
    TRADE_UP_STATTRAK_FILTER.statTrak,
  ],
  defaultStatTrakFilter: TRADE_UP_STATTRAK_FILTER.all,
  candidateLimit: 40,
  resultLimit: 20,
  maxContracts: 500,
} as const;

export const REMOTE_STATUS = { loading: "loading", error: "error", ready: "ready" } as const;

/** The first-load state of the server's event stream. */
export const SNAPSHOT_CONNECTION = {
  connecting: "connecting",
  open: "open",
  /** The stream failed before any snapshot arrived (server down, proxy error). */
  disconnected: "disconnected",
  /** The server answered with a snapshot this page can't read (version mismatch). */
  incompatible: "incompatible",
  /** The stream dropped after data arrived; the last snapshot stays on screen while it reconnects. */
  reconnecting: "reconnecting",
} as const;

/** Re-opening a closed event stream (a proxy 502 closes an EventSource for good). */
export const STREAM_RECONNECT = {
  /** Wait before each attempt; the last delay repeats until the server answers. */
  delaysMs: [1_000, 3_000, 10_000, 30_000],
} as const;

export const REMOTE_DATA = {
  /** Query parameter naming the account a request is about; data never carries across it. */
  scopeParam: "account",
  /** Debug label of the key each `useRemoteData` reports stale loads under. */
  staleKeyDescription: "remote-data",
  /** Wait this long after a revision-only change before refetching, so bursts of pushes collapse into one request. */
  revisionDebounceMs: 600,
  /** Most responses kept for instant re-display; the oldest is evicted first. */
  cacheMaxEntries: 16,
  /** Query paths whose URLs are unbounded (one per selection), so their responses are never cached. */
  uncachedPathPrefixes: ["/api/tradeup/odds", "/api/tradeup/find"],
  visibleState: "visible",
  /** Responses at or above this status are server faults and worth retrying. */
  serverErrorStatus: 500,
  /** Wait before each automatic retry of a failed load; no retries once these are used up. */
  retryDelaysMs: [2_000, 5_000, 15_000, 30_000],
} as const;

export const AUTH_STATUS = {
  signedOut: "signed-out",
  /** A tracked account that hasn't been connected yet (accounts connect on first use). */
  idle: "idle",
  qrPending: "qr-pending",
  connecting: "connecting",
  ready: "ready",
  error: "error",
} as const;

export const STORAGE_LIMITS = {
  qrLoginTimeoutMs: 120_000,
  webSessionTimeoutMs: 15_000,
  /** How long to wait for the Game Coordinator to answer a session request. */
  gcConnectTimeoutMs: 30_000,
  /** How long the CS2 session is held after the last action, so back-to-back actions share one. */
  gcIdleReleaseMs: 5_000,
  reconnectBaseMs: 2_000,
  reconnectMaxMs: 5 * 60_000,
  /** Every login attempt while Steam is throttling extends the throttle, so wait this long between them. */
  throttleCooldownMs: 15 * 60_000,
  /** How long to wait for the GC to confirm one item move. */
  moveConfirmTimeoutMs: 15_000,
  /** Pause between moves so the GC is never flooded. */
  moveGapMs: 300,
  /** CS2 caps custom names (name tags, storage units) at this many characters. */
  unitNameMaxLength: 20,
  /** Longest free-text note kept on one item. */
  itemNoteMaxLength: 280,
  /** How long to wait for the GC to report the new name. */
  renameConfirmTimeoutMs: 10_000,
  /** How long to wait for the GC to confirm a Terminal activation. */
  activateConfirmTimeoutMs: 15_000,
  /** How long to wait for the GC to send a Terminal's offer. */
  offerTimeoutMs: 15_000,
  /** CS2 storage units hold at most this many items. */
  unitCapacity: 1000,
  maxItemsPerTransfer: 1000,
  maxRequestBytes: 1_000_000,
  contentsSettleMs: 15_000,
  contentsPollMs: 100,
} as const;

export const SSE_KEEP_ALIVE_MS = 15_000;

const ITEM_API_BASE = "https://raw.githubusercontent.com/ByMykel/CSGO-API/main/public/api/en";

/** Public item metadata (names, Steam CDN images, collections). */
export const ITEM_DATA = {
  baseUrl: ITEM_API_BASE,
  files: [
    "skins_not_grouped",
    "base_weapons",
    "crates",
    "keys",
    "tools",
    "agents",
    "collectibles",
    "stickers",
    "patches",
    "graffiti",
    "keychains",
    "highlights",
    "music_kits",
  ],
  cachePrefix: "items:",
  cacheTtlMs: 24 * 60 * 60 * 1000,
  fetchTimeoutMs: 60_000,
} as const;

export const PRICE_DATA = {
  /** Static USD price files per marketplace plus an exchange-rate file, all from CSGOTrader. */
  baseUrl: "https://prices.csgotrader.app/latest",
  ratesFile: "exchange_rates",
  /** Bumped when the stored book shape changes (v2 added Doppler phase prices). */
  cachePrefix: "prices:v2:",
  cacheTtlMs: 10 * 60 * 1000,
  fetchTimeoutMs: 30_000,
} as const;

/** Steam economy images accept a size suffix; keeps thumbnails small. */
export const IMAGE_SIZE_SUFFIX = "/128fx128f";
export const STEAM_ECONOMY_IMAGE_MARKER = "/economy/image/";

export const ITEM_DEF = {
  sticker: 1209,
  patch: 4609,
  sealedGraffiti: 1348,
  graffiti: 1349,
  charm: 1355,
  storageUnit: 1201,
  musicKit: 1314,
} as const;

export const CS2_APP_ID = 730;

/** GC message ids sent without a wrapper in globaloffensive. */
export const GC_MESSAGE = { nameItem: 1006, openCrate: 2534, loadTerminalOffer: 2536 } as const;

/** EResults meaning the saved refresh token itself is no longer valid (steam-user EResult). */
export const TOKEN_REJECTED_ERESULTS: readonly number[] = [5, 15, 26, 27, 43, 65];

/** EResults (RateLimitExceeded, AccountLoginDeniedThrottle) meaning Steam is throttling logins from here. */
export const LOGIN_THROTTLED_ERESULTS: readonly number[] = [84, 87];

/** Cache key holding the time (ms since epoch) before which we won't try to log in again. */
export const LOGIN_COOLDOWN_KEY = "steam-login-cooldown-until";

export const LOGIN_THROTTLED_MESSAGE = "Steam is rate-limiting logins from this network.";

/** EResult for "another client of this type signed in to the account" (LogonSessionReplaced). */
export const SESSION_REPLACED_ERESULT = 34;

export const SESSION_REPLACED_MESSAGE =
  "This Steam account is signed in somewhere else (another OpenInventory or the Steam app). Steam allows one client session at a time, so close the other one, then press Sign in to take over.";

export const CS2_RUNNING_MESSAGE =
  "CS2 is running on another device, so OpenInventory can't open a session right now. Close CS2 to continue.";

export const GC_TIMEOUT_MESSAGE = "The CS2 Game Coordinator didn't respond in time.";

/** Raw GC attribute ids (item attribute definition indexes). */
export const GC_ATTRIBUTE = {
  killEater: 80,
  musicId: 166,
  sprayTintId: 233,
  keychainId: 299,
  keychainPattern: 306,
  keychainHighlight: 314,
  keychainSticker: 321,
  questPointsRemaining: 169,
  expirationDate: 183,
  purchasePrice: 316,
} as const;

/** A Terminal reports this many points once it is showing its final offer. */
export const FINAL_OFFER_POINTS = 4_294_967_291;

export const SOUVENIR_QUALITY = 12;

export const TRADE_UP = {
  inputCount: 10,
  /** Covert skins trade up to a knife or glove, five at a time. */
  covertRarity: "rarity_ancient_weapon",
  covertInputCount: 5,
  /** Colour of a knife/glove outcome (same gold as the case-opening list). */
  specialColor: "#d4af37",
  /**
   * Odds of each phase within a Doppler-family finish (the finish itself is one
   * equal share of its knife). Fitted to a reference trade-up calculator's output.
   */
  phaseWeights: {
    doppler: {
      "Phase 1": 0.2,
      "Phase 2": 0.2,
      "Phase 3": 0.2,
      "Phase 4": 0.2,
      Ruby: 0.09,
      Sapphire: 0.09,
      "Black Pearl": 0.02,
    },
    gammaDoppler: {
      "Phase 1": 0.23,
      "Phase 2": 0.23,
      "Phase 3": 0.23,
      "Phase 4": 0.23,
      Emerald: 0.08,
    },
  },
  gammaDopplerName: "Gamma Doppler",
  defaultInputRarity: "rarity_rare_weapon",
  /** In-game tier colours, as the item data reports them. */
  rarityColors: {
    rarity_common_weapon: "#b0c3d9",
    rarity_uncommon_weapon: "#5e98d9",
    rarity_rare_weapon: "#4b69ff",
    rarity_mythical_weapon: "#8847ff",
    rarity_legendary_weapon: "#d32ce6",
    rarity_ancient_weapon: "#eb4b4b",
  },
  rarityOrder: [
    "rarity_common_weapon",
    "rarity_uncommon_weapon",
    "rarity_rare_weapon",
    "rarity_mythical_weapon",
    "rarity_legendary_weapon",
    "rarity_ancient_weapon",
  ],
} as const;

export const WEAR_BANDS = [
  { name: "Factory New", max: 0.07 },
  { name: "Minimal Wear", max: 0.15 },
  { name: "Field-Tested", max: 0.38 },
  { name: "Well-Worn", max: 0.45 },
  { name: "Battle-Scarred", max: 1.0001 },
] as const;

/** The band any float beyond the others falls into; destructured so it stays non-undefined under `noUncheckedIndexedAccess`. */
export const [, , , , WORST_WEAR_BAND] = WEAR_BANDS;

export const DASHBOARD = {
  dayMs: 86_400_000,
  topHoldingCount: 10,
  /** Rows shown in each of the lowest-float, highest-float and stacks lists. */
  highlightCount: 5,
  /** A stack is two or more copies of the same item. */
  stackMinCount: 2,
  wearOrder: ["Factory New", "Minimal Wear", "Field-Tested", "Well-Worn", "Battle-Scarred"],
} as const;

/** GC ItemCustomizationNotification ids used to confirm storage unit moves. */
/** GC ItemCustomizationNotification id confirming a crate/Terminal was opened. */
export const UNLOCK_CRATE_NOTIFICATION = 1007;

export const CASKET_NOTIFICATION = {
  contents: 1012,
  tooFull: 1011,
  added: 1013,
  removed: 1014,
  inventoryFull: 1015,
} as const;

/**
 * The GC lists placeholder ("default") items whose ids have the top four bits set
 * (0xF000…), with the def index in the low bits. Real assets have small ids.
 */
export const PLACEHOLDER_ITEM_ID = { shiftBits: 60n, topNibble: 0xfn } as const;
