pub const LABEL: &str = "Value over time";
pub const HEIGHT: f32 = 280.0;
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

pub const STROKE_WIDTH: f32 = 2.0;
pub const DOT_RADIUS: f32 = 4.0;
pub const AXIS_FONT_SIZE: f32 = 10.0;
pub const AXIS_LINE: f32 = 16.0;
/// From the top of an axis label's line to the middle of its small letters, and to its baseline.
pub const AXIS_MIDDLE: f32 = 9.0;
pub const AXIS_BASELINE: f32 = 11.5;
/// Wide enough for any date label.
pub const DATE_BOX: f32 = 160.0;
/// From an amount to the left edge of the plot, and from a date to the bottom of the chart.
pub const Y_LABEL_GAP: f32 = 12.0;
pub const X_LABEL_GAP: f32 = 6.0;
pub const TOOLTIP_GAP: f32 = 14.0;
/// The tooltip's middle stays this far from either side.
pub const TOOLTIP_MARGIN: f32 = 56.0;
/// Wide enough for any tooltip, which sits in its middle.
pub const TOOLTIP_BOX: f32 = 320.0;
/// Puts a hairline on whole pixels.
pub const HAIRLINE_OFFSET: f64 = 0.5;
/// The area under the line is a flat wash of the accent, never a gradient.
pub const AREA_OPACITY: f32 = 0.09;
/// The line is thinned in strips this wide, in px. The line itself is wider, so nothing is lost.
pub const STRIP_WIDTH: f64 = 1.0;
