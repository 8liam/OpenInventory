use gpui::{Pixels, px};

pub const HEIGHT: f32 = 120.0;
pub const MAX_MONTHS: usize = 24;
/// Up to this many months each bar has its own count and month. Beyond it only the ends do.
pub const LABELLED_MAX: usize = 12;
/// Up to this many bars the month under each is written in full. Past it there is only the month's
/// number, and the ends have the year.
pub const FULL_MONTH_MAX: usize = 6;
/// What a labelled column keeps free for the count above its bar and the month below.
pub const LABEL_RESERVE: f32 = 40.0;
/// The smallest bar, so a month with a few openings is still there next to a big one.
pub const MIN_BAR: f32 = 2.0;
/// Bars never get wider, so a couple of months are not two slabs.
pub const MAX_COLUMN: Pixels = px(56.0);
pub const OPACITY: f32 = 0.85;
pub const SUMMARY: &str = "View monthly counts";
/// Between the year and the month in "2026-09".
pub const MONTH_SEPARATOR: char = '-';
/// The first of the chart colours.
pub const BAR_COLOR: &str = "var(--chart-1)";
