pub const SIZE: f64 = 168.0;
pub const RADIUS: f64 = 40.0;
pub const STROKE_WIDTH: &str = "14";
/// SVG units per side of the square viewBox.
pub const VIEW_BOX_SIDE: f64 = 100.0;
pub const VIEW_BOX: &str = "0 0 100 100";
pub const CENTER: &str = "50";
/// Starts the first slice at the top instead of the right.
pub const START_AT_TOP: &str = "rotate(-90 50 50)";
/// Gap between neighbouring slices in screen px; the card shows through it.
pub const GAP_PX: f64 = 2.0;
/// Smallest drawn slice, in percent of the ring.
pub const MIN_DASH: f64 = 0.01;
/// Other slices fade to this while one is highlighted, so the highlighted one keeps its colour.
pub const DIMMED_OPACITY: &str = "0.45";
/// Cross-fade time for the centre readout when the hovered slice changes.
pub const FADE: &str = "150ms";
pub const FALLBACK_COLOR: &str = "var(--muted-foreground)";

pub const TOTAL_CLASS: &str = "pointer-events-none absolute inset-0 flex flex-col items-center justify-center px-8 text-center transition-opacity";
pub const READOUT_CLASS: &str = "donut-readout pointer-events-none absolute inset-0 flex flex-col items-center justify-center px-8 text-center transition-opacity";
pub const LABEL_CLASS: &str = "max-w-full truncate text-xs text-muted-foreground";
pub const FIGURE_CLASS: &str = "figure text-xl";
pub const SHARE_CLASS: &str = "tabular text-xs text-muted-foreground";
