pub const ICON_SIZE: u32 = 14;
pub const RECONNECTING: &str = "Lost the live connection to the server. Reconnecting…";
pub const REFRESH_FAILED: &str = "Couldn't refresh this page.";
pub const RETRY: &str = "Retry now";

/// Says how old the data on screen is, e.g. "Showing data from 2:04 PM (5 minutes ago)."
pub fn showing_since(time: &str, relative: &str) -> String {
    format!("Showing data from {time} ({relative}).")
}

/// Lays out nothing itself; it only notices focus inside the banner.
pub const WRAPPER_CLASS: &str = "contents";
pub const MESSAGE_CLASS: &str = "flex min-w-0 items-center gap-2";
pub const ICON_CLASS: &str = "shrink-0 text-warning";
pub const ROOT_CLASS: &str = "flex shrink-0 flex-wrap items-center justify-between gap-x-3 gap-y-2 border-y border-border-strong py-2.5 text-xs";
