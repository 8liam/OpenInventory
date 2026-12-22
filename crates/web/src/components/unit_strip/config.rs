/// Pixels of slack when deciding whether a card is fully in view (sub-pixel layout).
pub const TOLERANCE: i32 = 2;
pub const ICON_SIZE: u32 = 14;
pub const REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";
/// What takes focus in a card: its select control.
pub const FOCUS_TARGET: &str = "button";
pub const SCROLL_LABEL: &str = "Storage units";

/// A column of its own so the units list can still scroll vertically beside the contents.
pub const ROOT_CLASS: &str =
    "relative flex min-h-0 min-w-0 shrink-0 flex-col @min-[56rem]/storage:shrink";
/// Fades the cut-off edge so a card is visibly "continued", not just clipped.
pub const FADE_AFTER_CLASS: &str =
    "[mask-image:linear-gradient(to_right,#000_calc(100%-6.5rem),transparent)]";
pub const FADE_BEFORE_CLASS: &str =
    "[mask-image:linear-gradient(to_right,transparent,#000_2.5rem)]";
pub const FADE_BOTH_CLASS: &str = "[mask-image:linear-gradient(to_right,transparent,#000_2.5rem,#000_calc(100%-6.5rem),transparent)]";
pub const MORE_CLASS: &str = "absolute right-1 top-1/2 z-10 inline-flex h-7 -translate-y-1/2 items-center gap-1 rounded-full border bg-card px-2.5 text-xs font-medium hover:bg-muted @min-[56rem]/storage:hidden";

pub fn more(count: usize) -> String {
    format!("+{count} more")
}

pub fn show_more(count: usize) -> String {
    let units = if count == 1 { "unit" } else { "units" };
    format!("Show {count} more storage {units}")
}
