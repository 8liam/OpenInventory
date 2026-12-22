/// Lists longer than this get a search box.
pub const SEARCH_THRESHOLD: usize = 7;
pub const SEARCH_PLACEHOLDER: &str = "Search";
pub const NO_MATCHES: &str = "No matches";
pub const ICON_SIZE: u32 = 14;
pub const TRIGGER_ICON_SIZE: u32 = 16;

/// A square, touch-sized button that opens the list when the trigger is only an icon.
pub const ICON_TRIGGER_CLASS: &str = "grid size-8 shrink-0 place-items-center rounded-md text-muted-foreground transition-colors hover:bg-muted hover:text-foreground aria-expanded:bg-muted aria-expanded:text-foreground disabled:pointer-events-none disabled:opacity-50 max-sm:size-9";
pub const FIELD_TRIGGER_CLASS: &str = "flex h-8 w-full items-center justify-between gap-2 rounded-md border border-control bg-background pl-2.5 pr-2 text-left text-foreground transition-colors hover:bg-muted disabled:pointer-events-none disabled:opacity-45 max-sm:h-9";

pub const POPOVER_CLASS: &str = "fixed z-50 flex flex-col overflow-hidden rounded-md border border-border-strong bg-card text-foreground outline-none";
pub const SEARCH_ROW_CLASS: &str = "flex h-9 shrink-0 items-center gap-2 border-b px-2.5";
pub const SEARCH_ICON_CLASS: &str = "shrink-0 text-muted-foreground";
pub const SEARCH_INPUT_CLASS: &str =
    "no-focus-ring min-w-0 flex-1 bg-transparent outline-none placeholder:text-muted-foreground";
pub const LIST_CLASS: &str = "no-focus-ring overflow-y-auto p-1 outline-none";
pub const OPTION_CLASS: &str =
    "flex min-h-8 cursor-pointer items-center gap-2 rounded-sm px-2 py-1";
pub const OPTION_ACTIVE_CLASS: &str = "bg-muted";
/// The chosen option: ink tick and semibold, so it reads without colour.
pub const OPTION_SELECTED_CLASS: &str = "font-semibold";
pub const OPTION_DISABLED_CLASS: &str = "cursor-not-allowed opacity-45";
pub const CHECK_CLASS: &str = "shrink-0 text-accent-ink";
pub const HINT_CLASS: &str = "block truncate text-xs text-muted-foreground";
pub const DETAIL_CLASS: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
pub const EMPTY_CLASS: &str = "px-2 py-1.5 text-muted-foreground";

/// Distances in px.
pub const GAP: f64 = 6.0;
pub const VIEWPORT_MARGIN: f64 = 8.0;
pub const MAX_LIST_HEIGHT: f64 = 280.0;
pub const MIN_LIST_WIDTH: f64 = 176.0;

pub const OPEN_KEYS: [&str; 4] = ["ArrowDown", "ArrowUp", "Enter", " "];
pub const NEXT_KEY: &str = "ArrowDown";
pub const PREVIOUS_KEY: &str = "ArrowUp";
pub const COMMIT_KEY: &str = "Enter";
pub const CLOSE_KEY: &str = "Escape";
/// Closes the list and lets focus move on as usual.
pub const LEAVE_KEY: &str = "Tab";
pub const HOME_KEY: &str = "Home";
pub const END_KEY: &str = "End";
