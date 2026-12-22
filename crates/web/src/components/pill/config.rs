pub const CHECK_SIZE: u32 = 11;
pub const CHECK_STROKE: f64 = 2.5;

pub const BASE_CLASS: &str = "inline-flex h-7 items-center gap-1.5 rounded-md border px-2.5 text-xs whitespace-nowrap transition-colors disabled:cursor-not-allowed disabled:opacity-45";
pub const IDLE_CLASS: &str = "border-control text-foreground hover:bg-muted";
/// Pressed fills lime and gains a tick, so the state survives greyscale.
pub const ACTIVE_CLASS: &str = "border-accent-edge bg-accent font-semibold text-accent-foreground";
pub const CHECK_CLASS: &str = "shrink-0";
