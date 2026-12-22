pub const ICON_SIZE: u32 = 12;
/// The button keeps focus while a sync runs, so it dims instead of using `disabled`.
pub const BUSY_CLASS: &str = "opacity-60";
pub const SPIN_CLASS: &str = "motion-safe:animate-spin";
pub const ROOT_CLASS: &str =
    "flex flex-wrap items-center justify-between gap-3 border-y border-border-strong py-3";
pub const STATUS_CLASS: &str = "min-w-0 text-xs text-muted-foreground";
pub const PROGRESS_CLASS: &str = "tabular";
pub const ERROR_CLASS: &str = "text-destructive";
