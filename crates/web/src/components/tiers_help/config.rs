pub const ICON_SIZE: u32 = 14;
pub const CLOSE_KEY: &str = "Escape";
/// Popover width in px; shrinks to the viewport (minus margins) on narrow screens.
pub const WIDTH: f64 = 304.0;
pub const VIEWPORT_MARGIN: f64 = 8.0;
pub const GAP: f64 = 6.0;

pub const ROOT_CLASS: &str = "relative";
/// Desktop keeps the 32px icon button; touch screens and phones get a 36px square, the height of
/// the selects beside it.
pub const TRIGGER_CLASS: &str =
    "px-2 aria-expanded:bg-muted aria-expanded:text-foreground max-sm:size-9 pointer-coarse:size-9";
pub const PANEL_CLASS: &str = "fixed z-50 max-h-[70vh] overflow-y-auto rounded-md border bg-card p-3 text-xs text-foreground border-border-strong";
pub const TITLE_CLASS: &str = "text-sm font-medium";
pub const INTRO_CLASS: &str = "mt-1 text-muted-foreground";
pub const SIGNALS_CLASS: &str = "mt-2 space-y-1 text-muted-foreground";
pub const SIGNAL_LABEL_CLASS: &str = "font-medium text-foreground";
pub const POINTS_CLASS: &str = "mt-2 list-disc space-y-1 pl-4 text-muted-foreground";
