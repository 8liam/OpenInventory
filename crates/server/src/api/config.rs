pub(super) const HEALTH_PATH: &str = "/healthz";
pub(super) const HEALTH_BODY: &str = "ok";
pub(super) const API_PREFIX: &str = "/api/";

pub(super) const INDEX_FILE: &str = "index.html";
/// Trunk and Vite both put a hash in the name of every file in here.
pub(super) const ASSETS_FOLDER: &str = "assets";
pub(super) const BROTLI_SUFFIX: &str = ".br";

/// Pages are asked for by path alone, so any origin does for reading a URL.
pub(super) const URL_BASE: &str = "http://localhost";

/// The most digits a Game Coordinator item id has.
pub(super) const ITEM_ID_MAX_DIGITS: usize = 20;

/// Where the price scopes the dashboard has been viewed in are kept.
pub(super) const TRACKED_SCOPES_KEY: &str = "pref:price-scopes";
pub(super) const SCOPE_SEPARATOR: char = ':';

/// The most of an oversized body that is read and thrown away. A client only sees the answer once
/// it has sent its body.
pub(super) const MAX_DISCARDED_BYTES: usize = 16 * 1024 * 1024;

/// How long to wait before accepting again when the system is out of sockets.
pub(super) const ACCEPT_RETRY: std::time::Duration = std::time::Duration::from_secs(1);

/// Item pictures come from Steam's own hosts, and from the public repository behind the item data.
pub(super) const IMAGE_HOST_SUFFIX: &str = ".steamstatic.com";
pub(super) const IMAGE_HOSTS: [&str; 1] = ["raw.githubusercontent.com"];
pub(super) const IMAGE_URL_PARAMETER: &str = "url";
pub(super) const IMAGE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);
pub(super) const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
/// An item keeps its picture, but not every host puts a hash in the name.
pub(super) const IMAGE_CACHE: &str = "private, max-age=604800";
/// Where a picture's first bytes say what it is: offset, bytes, content type.
pub(super) const IMAGE_TYPES: [(usize, &[u8], &str); 3] = [
    (0, b"\x89PNG\r\n\x1a\n", "image/png"),
    (0, b"\xff\xd8\xff", "image/jpeg"),
    (8, b"WEBP", "image/webp"),
];

pub(super) mod message {
    pub const INTERNAL: &str = "Internal error";
    pub const MALFORMED_TARGET: &str = "Malformed request target";
    pub const NOT_FOUND: &str = "Not found";
    pub const METHOD_NOT_ALLOWED: &str = "Method not allowed";
    pub const TOO_LARGE: &str = "Request too large";
    pub const TOO_SLOW: &str = "Request timed out";
    pub const NOT_JSON: &str = "Body must be JSON";
    pub const JSON_TYPE_REQUIRED: &str = "Content-Type must be application/json";
    pub const CROSS_ORIGIN: &str = "Cross-origin request blocked";
    pub const CHOOSE_ACCOUNT: &str = "Choose an account for this request";
    pub const NOT_CONNECTED: &str = "That account isn't connected yet";
    pub const INVALID_TRANSFER: &str = "Invalid transfer request";
    pub const INVALID_PLAN: &str = "Invalid plan";
    pub const INVALID_ACTIVATION: &str = "Invalid activation request";
    pub const INVALID_RENAME: &str = "Invalid rename request";
    pub const INVALID_NOTE: &str = "Invalid note request";
    pub const UNKNOWN_LABEL: &str = "Unknown account label";
    pub const INVALID_CURRENCY: &str = "Invalid currency";
    pub const INVALID_MARKETPLACE: &str = "Invalid marketplace";
    pub const INVALID_KIND: &str = "Invalid kind";
    pub const INVALID_STAT_TRAK: &str = "Invalid StatTrak filter";
    pub const INVALID_IMAGE: &str = "Invalid image address";
    pub const IMAGE_UNAVAILABLE: &str = "The image could not be loaded";
    pub const NOT_A_TERMINAL: &str = "That item isn't a Terminal";
    pub const TERMINAL_ACTIVE: &str = "That Terminal is already active";
    pub const NOT_AN_ACTIVE_TERMINAL: &str = "That isn't an active Terminal";
}
