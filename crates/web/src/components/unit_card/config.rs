use oi_core::storage::config::storage_limits::UNIT_CAPACITY;

pub const PREVIEW_COUNT: usize = 4;
pub const THUMB_SIZE: u32 = 28;
/// A fixed width in the stacked strip; the whole column once Storage sits side by side.
pub const WIDTH_CLASS: &str = "w-64 @min-[56rem]/storage:w-full";

/// The crate: one dot per slot, filled in order. 50 x 20 is the unit's 1,000 slots.
pub const CAPACITY: u32 = UNIT_CAPACITY;
pub const COLUMNS: u32 = 50;
pub const DOT_RADIUS: f64 = 0.32;
/// From this share of capacity (0.95) the count turns amber with a warning icon.
pub const WARN_FROM: u32 = CAPACITY / 100 * 95;
pub const ICON_SIZE: u32 = 12;

pub const FULL: &str = "Full";
pub const NEARLY_FULL: &str = "Nearly full";

pub fn capacity(count: &str, capacity: &str) -> String {
    format!("{count} / {capacity}")
}

pub fn slots(count: u32, capacity: u32) -> String {
    format!("{count} of {capacity} slots used")
}

pub const ROOT_CLASS: &str = "relative shrink-0 rounded-lg border border-control bg-card p-3 text-left transition-colors hover:bg-muted";
pub const SELECTED_CLASS: &str = "border-accent-ink bg-muted";
pub const HIT_CLASS: &str = "focus-inset absolute inset-0 rounded-lg";
pub const HEADER_CLASS: &str =
    "pointer-events-none relative flex items-start justify-between gap-3";
pub const NAME_CLASS: &str = "min-w-0";
pub const COUNT_CLASS: &str = "mt-0.5 text-xs text-muted-foreground";
pub const VALUE_CLASS: &str = "shrink-0 font-mono text-[13px] tabular-nums";
pub const VALUE_SKELETON_CLASS: &str = "h-lh w-16 shrink-0";
pub const DOTS_CLASS: &str = "pointer-events-none relative mt-3 block h-auto w-full";
pub const EMPTY_DOT_CLASS: &str = "fill-slot-empty";
pub const STORED_DOT_CLASS: &str = "fill-fill-2";
pub const FOOTER_CLASS: &str =
    "pointer-events-none relative mt-2.5 flex items-center justify-between gap-3";
pub const CAPACITY_CLASS: &str =
    "inline-flex shrink-0 items-center whitespace-nowrap gap-1 font-mono text-xs tabular-nums";
pub const WARN_CLASS: &str = "text-warning";
pub const FULL_CLASS: &str = "text-destructive";
pub const FULL_TEXT_CLASS: &str = "font-sans";
/// One row only: a thumbnail that does not fit wraps out of sight instead of being sliced.
pub const THUMBS_CLASS: &str = "flex h-7 min-w-0 flex-wrap justify-end gap-1 overflow-hidden";
pub const THUMB_SKELETON_CLASS: &str = "rounded-sm";
