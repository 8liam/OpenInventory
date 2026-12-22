pub const ROOT_CLASS: &str = "flex items-center gap-2.5 text-muted-foreground";
pub const GROUP_CLASS: &str = "flex items-center gap-2";
pub const OPTION_CLASS: &str = "group relative size-[22px] rounded-full opacity-55 transition duration-150 hover:scale-110 hover:opacity-100 focus-visible:opacity-100 focus-visible:outline-2 focus-visible:outline-offset-[3px] focus-visible:outline-accent-ink";
pub const OPTION_ACTIVE_CLASS: &str =
    "opacity-100 ring-2 ring-current ring-offset-2 ring-offset-background";
pub const TOOLTIP_CLASS: &str = "pointer-events-none absolute bottom-[130%] left-1/2 -translate-x-1/2 whitespace-nowrap z-10 rounded-md border bg-card px-2 py-1 text-[11px] text-foreground border-border-strong opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100";
pub const CURRENT_CLASS: &str = "text-foreground";
/// The keys that move the choice. Unlike the other radio groups, Home and End do nothing here.
pub const MOVE_KEYS: [&str; 4] = ["ArrowRight", "ArrowDown", "ArrowLeft", "ArrowUp"];
