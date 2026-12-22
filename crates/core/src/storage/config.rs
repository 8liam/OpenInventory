//! Endpoints, limits, messages and Game Coordinator constants.

use std::time::Duration;

/// Paths of the HTTP API.
pub mod storage_api {
    pub const REFRESH: &str = "/api/refresh";
    pub const ITEMS: &str = "/api/items";
    pub const DASHBOARD: &str = "/api/dashboard";
    pub const CASES: &str = "/api/cases";
    pub const CASES_SYNC: &str = "/api/cases/sync";
    pub const STATE: &str = "/api/state";
    /// An item picture from another host, named by its `url=`.
    pub const IMAGE: &str = "/api/image";
    pub const EVENTS: &str = "/api/events";
    pub const ACCOUNTS: &str = "/api/accounts";
    pub const ACCOUNT_LOGIN: &str = "/api/accounts/login";
    pub const ACCOUNT_LOGIN_CANCEL: &str = "/api/accounts/login/cancel";
    pub const ACCOUNT_REMOVE: &str = "/api/accounts/remove";
    pub const ACCOUNT_LABEL: &str = "/api/accounts/label";
    pub const ACCOUNT_CONNECT: &str = "/api/accounts/connect";
    pub const ACCOUNT_RECONNECT: &str = "/api/accounts/reconnect";
    pub const TRADE_UP: &str = "/api/tradeup";
    pub const TRADE_UP_ODDS: &str = "/api/tradeup/odds";
    pub const TRADE_UP_FINDER: &str = "/api/tradeup/find";
    pub const TRANSFER: &str = "/api/transfer";
    pub const TRANSFER_PLAN: &str = "/api/transfer/plan";
    pub const TRANSFER_CANCEL: &str = "/api/transfer/cancel";
    pub const TRANSFER_DISMISS: &str = "/api/transfer/dismiss";
    pub const RENAME_UNIT: &str = "/api/units/rename";
    pub const ITEM_NOTE: &str = "/api/items/note";
    pub const ACTIVATE_TERMINAL: &str = "/api/terminals/activate";
    pub const TERMINAL_OFFER: &str = "/api/terminals/offer";
    pub const TERMINAL_NEXT_OFFER: &str = "/api/terminals/next-offer";
    pub const WATCHLIST: &str = "/api/watchlist";
    pub const WATCHLIST_SEARCH: &str = "/api/watchlist/search";
    pub const WATCHLIST_ADD: &str = "/api/watchlist/add";
    pub const WATCHLIST_REMOVE: &str = "/api/watchlist/remove";
}

/// Re-opening a closed event stream (a proxy 502 closes an `EventSource` for good). Waits before
/// each attempt; the last delay repeats until the server answers.
pub const STREAM_RECONNECT_DELAYS: [Duration; 4] = [
    Duration::from_secs(1),
    Duration::from_secs(3),
    Duration::from_secs(10),
    Duration::from_secs(30),
];

/// Loading pages' data in the browser.
pub mod remote_data {
    use std::time::Duration;

    use super::storage_api;

    /// Query parameter naming the account a request is about; data never carries across it.
    pub const SCOPE_PARAM: &str = "account";
    /// Wait this long after a revision-only change before refetching, so bursts of pushes collapse
    /// into one request.
    pub const REVISION_DEBOUNCE: Duration = Duration::from_millis(600);
    /// Most responses kept for instant re-display; the oldest is evicted first.
    pub const CACHE_MAX_ENTRIES: usize = 16;
    /// Query paths whose URLs are unbounded (one per selection), so their responses are never
    /// cached.
    pub const UNCACHED_PATH_PREFIXES: [&str; 2] =
        [storage_api::TRADE_UP_ODDS, storage_api::TRADE_UP_FINDER];
    pub const VISIBLE_STATE: &str = "visible";
    /// Responses at or above this status are server faults and worth retrying.
    pub const SERVER_ERROR_STATUS: u16 = 500;
    /// Wait before each automatic retry of a failed load; no retries once these are used up.
    pub const RETRY_DELAYS: [Duration; 4] = [
        Duration::from_secs(2),
        Duration::from_secs(5),
        Duration::from_secs(15),
        Duration::from_secs(30),
    ];
}

/// Timeouts and sizes of Steam, Game Coordinator and API work.
pub mod storage_limits {
    use std::time::Duration;

    pub const QR_LOGIN_TIMEOUT: Duration = Duration::from_secs(120);
    pub const WEB_SESSION_TIMEOUT: Duration = Duration::from_secs(15);
    /// How long to wait for the Game Coordinator to answer a session request.
    pub const GC_CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
    /// How long the CS2 session is held after the last action, so back-to-back actions share one.
    pub const GC_IDLE_RELEASE: Duration = Duration::from_secs(5);
    pub const RECONNECT_BASE: Duration = Duration::from_secs(2);
    pub const RECONNECT_MAX: Duration = Duration::from_secs(5 * 60);
    /// Every login attempt while Steam is throttling extends the throttle, so wait this long
    /// between them.
    pub const THROTTLE_COOLDOWN: Duration = Duration::from_secs(15 * 60);
    /// How long to wait for the GC to confirm one item move.
    pub const MOVE_CONFIRM_TIMEOUT: Duration = Duration::from_secs(15);
    /// Pause between moves so the GC is never flooded.
    pub const MOVE_GAP: Duration = Duration::from_millis(300);
    /// CS2 caps custom names (name tags, storage units) at this many characters.
    pub const UNIT_NAME_MAX_LENGTH: usize = 20;
    /// Longest free-text note kept on one item.
    pub const ITEM_NOTE_MAX_LENGTH: usize = 280;
    /// How long to wait for the GC to report the new name.
    pub const RENAME_CONFIRM_TIMEOUT: Duration = Duration::from_secs(10);
    /// How long to wait for the GC to confirm a Terminal activation.
    pub const ACTIVATE_CONFIRM_TIMEOUT: Duration = Duration::from_secs(15);
    /// How long to wait for the GC to send a Terminal's offer.
    pub const OFFER_TIMEOUT: Duration = Duration::from_secs(15);
    /// CS2 storage units hold at most this many items.
    pub const UNIT_CAPACITY: u32 = 1000;
    pub const MAX_ITEMS_PER_TRANSFER: usize = 1000;
    pub const MAX_REQUEST_BYTES: usize = 1_000_000;
    pub const CONTENTS_SETTLE: Duration = Duration::from_secs(15);
    pub const CONTENTS_POLL: Duration = Duration::from_millis(100);
}

pub const SSE_KEEP_ALIVE: Duration = Duration::from_secs(15);

/// Public item metadata (names, Steam CDN images, collections).
pub mod item_data {
    use std::time::Duration;

    pub const BASE_URL: &str =
        "https://raw.githubusercontent.com/ByMykel/CSGO-API/main/public/api/en";
    pub const FILES: [&str; 13] = [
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
    ];
    pub const CACHE_PREFIX: &str = "items:";
    pub const CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
    pub const FETCH_TIMEOUT: Duration = Duration::from_secs(60);
}

/// Static USD price files per marketplace plus an exchange-rate file, all from CSGOTrader.
pub mod price_data {
    use std::time::Duration;

    pub const BASE_URL: &str = "https://prices.csgotrader.app/latest";
    pub const RATES_FILE: &str = "exchange_rates";
    /// Bumped when the stored book shape changes (v2 added Doppler phase prices).
    pub const CACHE_PREFIX: &str = "prices:v2:";
    pub const CACHE_TTL: Duration = Duration::from_secs(10 * 60);
    pub const FETCH_TIMEOUT: Duration = Duration::from_secs(30);
}

/// Steam economy images accept a size suffix; keeps thumbnails small.
pub const IMAGE_SIZE_SUFFIX: &str = "/128fx128f";
pub const STEAM_ECONOMY_IMAGE_MARKER: &str = "/economy/image/";

/// EResults meaning the saved refresh token itself is no longer valid (steam-user EResult).
pub const TOKEN_REJECTED_ERESULTS: [i32; 6] = [5, 15, 26, 27, 43, 65];

/// EResults (RateLimitExceeded, AccountLoginDeniedThrottle) meaning Steam is throttling logins from
/// here.
pub const LOGIN_THROTTLED_ERESULTS: [i32; 2] = [84, 87];

/// Cache key holding the time (ms since epoch) before which we won't try to log in again.
pub const LOGIN_COOLDOWN_KEY: &str = "steam-login-cooldown-until";

pub const LOGIN_THROTTLED_MESSAGE: &str = "Steam is rate-limiting logins from this network.";

/// EResult for "another client of this type signed in to the account" (LogonSessionReplaced).
pub const SESSION_REPLACED_ERESULT: i32 = 34;

pub const SESSION_REPLACED_MESSAGE: &str = "This Steam account is signed in somewhere else (another OpenInventory or the Steam app). Steam allows one client session at a time, so close the other one, then press Sign in to take over.";

pub const CS2_RUNNING_MESSAGE: &str = "CS2 is running on another device, so OpenInventory can't open a session right now. Close CS2 to continue.";

pub const GC_TIMEOUT_MESSAGE: &str = "The CS2 Game Coordinator didn't respond in time.";

/// Figures behind the overview page.
pub mod dashboard {
    pub const DAY_MS: i64 = 86_400_000;
    pub const TOP_HOLDING_COUNT: usize = 10;
    /// Rows shown in each of the lowest-float, highest-float and stacks lists.
    pub const HIGHLIGHT_COUNT: usize = 5;
    /// A stack is two or more copies of the same item.
    pub const STACK_MIN_COUNT: u32 = 2;
    pub const WEAR_ORDER: [&str; 5] = [
        "Factory New",
        "Minimal Wear",
        "Field-Tested",
        "Well-Worn",
        "Battle-Scarred",
    ];
}
