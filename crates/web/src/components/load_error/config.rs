pub const DEFAULT_TITLE: &str = "Couldn't load this page";
pub const RETRY: &str = "Try again";
pub const RETRYING: &str = "Retrying…";
pub const ICON_SIZE: u32 = 12;
/// The button keeps focus while retrying, so it dims instead of using `disabled`.
pub const BUSY_CLASS: &str = "opacity-60";
pub const SPIN_CLASS: &str = "motion-safe:animate-spin";
pub const ROOT_CLASS: &str =
    "flex shrink-0 flex-wrap items-center justify-between gap-3 border-y border-border-strong py-3";
pub const BODY_CLASS: &str = "min-w-0";
pub const TITLE_CLASS: &str = "font-medium";
pub const MESSAGE_CLASS: &str = "mt-0.5 text-destructive";
