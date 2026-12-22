pub const LABEL: &str = "Value over time";
pub const HEIGHT: f64 = 280.0;
pub const PADDING_TOP: f64 = 16.0;
pub const PADDING_RIGHT: f64 = 12.0;
pub const PADDING_BOTTOM: f64 = 28.0;
pub const PADDING_LEFT: f64 = 96.0;
/// Room above and below the line, as a part of the range it spans.
pub const RANGE_PADDING: f64 = 0.12;
pub const Y_TICKS: u32 = 4;
/// Most x-axis intervals; narrower charts get fewer so labels never collide.
pub const MAX_X_TICKS: u32 = 4;
/// Minimum px between x-axis labels: dates, and the wider date-with-time labels.
pub const DATE_TICK_SPACING: f64 = 120.0;
pub const TIME_TICK_SPACING: f64 = 150.0;
/// Below this span, axis labels include the time of day.
pub const TIME_LABEL_SPAN_MS: i64 = 2 * 86_400_000;

pub const STROKE_WIDTH: &str = "2";
pub const DOT_RADIUS: &str = "4";
pub const AXIS_FONT_SIZE: &str = "10";
/// From an amount to the left edge of the plot, and from a date to the bottom of the chart.
pub const Y_LABEL_GAP: f64 = 12.0;
pub const X_LABEL_GAP: f64 = 6.0;
pub const TOOLTIP_GAP: f64 = 14.0;
/// The tooltip's middle stays this far from either side.
pub const TOOLTIP_MARGIN: f64 = 56.0;
/// Puts a hairline on whole pixels.
pub const HAIRLINE_OFFSET: f64 = 0.5;

/// The line is the accent mark; the area under it a flat 9% lime wash, never a gradient.
pub const LINE_COLOR: &str = "var(--accent-ink)";
pub const AREA_COLOR: &str = "var(--accent)";
pub const AREA_OPACITY: &str = "0.09";
pub const GRID_COLOR: &str = "var(--border-strong)";
pub const CROSSHAIR_COLOR: &str = "var(--foreground)";
pub const DOT_FILL: &str = "var(--card)";
pub const AXIS_COLOR: &str = "var(--muted-foreground)";

pub const AXIS_CLASS: &str = "font-mono tabular-nums";
pub const TOOLTIP_CLASS: &str = "pointer-events-none absolute whitespace-nowrap rounded-md border border-border-strong bg-card px-2 py-1.5 text-left text-foreground";
pub const TOOLTIP_VALUE_CLASS: &str = "font-mono text-xs font-medium tabular-nums";
pub const TOOLTIP_DATE_CLASS: &str = "text-[11px] text-muted-foreground";
