use std::time::Duration;

/// Hover waits this long so sweeping the pointer across icons doesn't flash tooltips.
pub const SHOW_DELAY: Duration = Duration::from_millis(300);
pub const CLOSE_KEY: &str = "Escape";
/// Widest the bubble gets (px); the placement clamps its centre using this as the width.
pub const MAX_WIDTH: f64 = 280.0;
pub const VIEWPORT_MARGIN: f64 = 8.0;
pub const GAP: f64 = 8.0;
/// Below this much room above the trigger (px) the bubble opens underneath instead.
pub const MIN_ROOM_ABOVE: f64 = 96.0;
/// Splits "Sticker | Team | Event" into its type and the readable remainder.
pub const NAME_SEPARATOR: &str = " | ";
pub const IMAGE_SIZE: u32 = 48;

pub const TRIGGER_CLASS: &str =
    "inline-flex shrink-0 rounded-sm outline-offset-2 focus-visible:outline-2";
pub const BUBBLE_CLASS: &str = "pointer-events-none fixed z-50 -translate-x-1/2 flex items-center gap-3 rounded-md border border-border-strong bg-card px-2.5 py-2 text-xs text-foreground";
pub const IMAGE_CLASS: &str = "shrink-0 object-contain";
pub const TEXT_CLASS: &str = "min-w-0";
pub const KIND_CLASS: &str =
    "text-[10px] font-medium uppercase tracking-[0.08em] text-muted-foreground";
pub const TITLE_CLASS: &str = "text-[13px] font-medium break-words";
pub const DETAIL_CLASS: &str = "mt-0.5 font-mono text-[11px] tabular-nums text-muted-foreground";
