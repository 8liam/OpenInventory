use std::time::Duration;

/// Wait after the last keystroke before asking the server, so typing sends one request.
pub const DEBOUNCE: Duration = Duration::from_millis(250);
pub const THUMB_SIZE: u32 = 32;
pub const ICON_SIZE: u32 = 14;
pub const CLEAR_KEY: &str = "Escape";

pub const INPUT_CLASS: &str = "h-9 w-full rounded-md border border-input bg-card px-2.5 placeholder:text-muted-foreground focus-visible:border-accent-ink sm:h-8 sm:max-w-md";
pub const LIST_CLASS: &str = "mt-2 max-h-80 divide-y overflow-y-auto rounded-md border bg-card";
pub const ROW_CLASS: &str = "flex items-center justify-between gap-3 px-3 py-2";
pub const PRICE_CLASS: &str = "tabular shrink-0 text-sm text-muted-foreground";
pub const NOTE_CLASS: &str = "mt-2 text-sm text-muted-foreground";
pub const ERROR_CLASS: &str = "mt-2 text-sm text-destructive";
