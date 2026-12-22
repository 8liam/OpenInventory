//! Classes of the settings page. Its tab icons are components, so they live in `oi-web`.

/// The page scrolls under the header like every other page's content; the container drives the
/// rail/tab layout.
pub const SCROLL_CLASS: &str = "@container min-h-0 flex-1 overflow-y-auto pb-4";
/// Tab row above the content while narrow; rail beside it once the container is wide.
pub const LAYOUT_CLASS: &str =
    "grid grid-cols-1 items-start gap-4 @2xl:grid-cols-[11rem_minmax(0,1fr)] @2xl:gap-6";
pub const CONTENT_CLASS: &str = "flex min-w-0 flex-col gap-5";
pub const SELECT_WIDTH: &str = "w-44 max-sm:w-full";
pub const REFRESH_ICON_SIZE: u32 = 14;
pub const SPINNING_CLASS: &str = "motion-safe:animate-spin";
pub const SCOPE_CLASS: &str = "mt-1 text-xs text-muted-foreground";
pub const SKIPPED_CLASS: &str = "mt-1 text-xs text-muted-foreground";
pub const ERROR_CLASS: &str = "mt-1 text-xs text-destructive";
pub const ACCOUNTS_LIST_CLASS: &str = "divide-y px-4 py-3";
