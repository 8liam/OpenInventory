//! Where everything in the chart goes, for a width and a series.

use super::config::{
    DATE_TICK_SPACING, HAIRLINE_OFFSET, HEIGHT, MAX_X_TICKS, PADDING_BOTTOM, PADDING_LEFT,
    PADDING_RIGHT, PADDING_TOP, RANGE_PADDING, TIME_LABEL_SPAN_MS, TIME_TICK_SPACING, Y_TICKS,
};
use oi_core::utils::format::format_compact_money_ticks;
use oi_core::utils::js_number::{to_fixed, to_js_string};
use oi_core::utils::smooth_path::{PlotPoint, monotone_path};

pub const PLOT_HEIGHT: f64 = HEIGHT - PADDING_TOP - PADDING_BOTTOM;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartPoint {
    /// Epoch ms.
    pub taken_at: i64,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct YTick {
    pub y: f64,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct XTick {
    pub x: f64,
    pub label: String,
    pub anchor: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plot {
    pub width: f64,
    /// Width of the area between the paddings.
    pub inner_width: f64,
    pub y_ticks: Vec<YTick>,
    pub x_ticks: Vec<XTick>,
    /// Every point of the series, placed.
    pub dots: Vec<PlotPoint>,
    pub line: String,
    pub area: String,
    start: f64,
    span: f64,
}

/// How the time axis writes its labels.
pub struct TimeLabels {
    pub date: fn(i64) -> String,
    pub date_time: fn(i64) -> String,
}

/// `value`, unless it is zero: JavaScript's `value || fallback`.
fn or(value: f64, fallback: f64) -> f64 {
    if value == 0.0 { fallback } else { value }
}

#[expect(clippy::cast_precision_loss, reason = "timestamps are far below 2^53")]
fn time(point: &ChartPoint) -> f64 {
    point.taken_at as f64
}

impl Plot {
    /// `None` until the chart has a width and two points.
    pub fn new(
        points: &[ChartPoint],
        width: f64,
        currency: &str,
        labels: &TimeLabels,
    ) -> Option<Self> {
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return None;
        };
        if width == 0.0 || points.len() < 2 {
            return None;
        }
        let values = points.iter().map(|point| point.value);
        let min = values.clone().fold(f64::INFINITY, f64::min);
        let max = values.fold(f64::NEG_INFINITY, f64::max);
        let pad = or(or(max - min, max), 1.0) * RANGE_PADDING;
        let low = (min - pad).max(0.0);
        let high = max + pad;
        let (start, end) = (time(first), time(last));
        let inner_width = width - PADDING_LEFT - PADDING_RIGHT;
        let x = |t: f64| PADDING_LEFT + ((t - start) / or(end - start, 1.0)) * inner_width;
        let y =
            |value: f64| PADDING_TOP + (1.0 - (value - low) / or(high - low, 1.0)) * PLOT_HEIGHT;

        let dots: Vec<PlotPoint> = points
            .iter()
            .map(|point| PlotPoint {
                x: x(time(point)),
                y: y(point.value),
            })
            .collect();
        let line = monotone_path(&dots);
        let bottom = to_js_string(PADDING_TOP + PLOT_HEIGHT);
        let area = format!(
            "{line} L{},{bottom} L{},{bottom} Z",
            to_fixed(x(end), 1),
            to_fixed(x(start), 1)
        );

        let y_values: Vec<f64> = (0..=Y_TICKS)
            .map(|tick| low + ((high - low) * f64::from(tick)) / f64::from(Y_TICKS))
            .collect();
        let y_ticks = y_values
            .iter()
            .zip(format_compact_money_ticks(&y_values, currency))
            .map(|(&value, label)| YTick {
                y: hairline(y(value)),
                label,
            })
            .collect();
        let show_time = last.taken_at - first.taken_at < TIME_LABEL_SPAN_MS;
        Some(Self {
            width,
            inner_width,
            y_ticks,
            x_ticks: x_ticks(start, end, inner_width, show_time, labels, x),
            dots,
            line,
            area,
            start,
            span: end - start,
        })
    }

    /// The point whose time is nearest to `offset` px from the chart's left edge.
    pub fn nearest(&self, points: &[ChartPoint], offset: f64) -> usize {
        let at = self.start + ((offset - PADDING_LEFT) / self.inner_width) * self.span;
        let mut best = (0, f64::INFINITY);
        for (index, point) in points.iter().enumerate() {
            let distance = (time(point) - at).abs();
            if distance < best.1 {
                best = (index, distance);
            }
        }
        best.0
    }
}

/// `Math.round(value) + 0.5`.
pub fn hairline(value: f64) -> f64 {
    (value + 0.5).floor() + HAIRLINE_OFFSET
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a Date drops the fraction too"
)]
fn x_ticks(
    start: f64,
    end: f64,
    inner_width: f64,
    show_time: bool,
    labels: &TimeLabels,
    x: impl Fn(f64) -> f64,
) -> Vec<XTick> {
    let (spacing, write) = if show_time {
        (TIME_TICK_SPACING, labels.date_time)
    } else {
        (DATE_TICK_SPACING, labels.date)
    };
    let most = f64::from(MAX_X_TICKS);
    let count = (inner_width / spacing).floor().max(1.0).min(most) as u32;
    let mut ticks: Vec<XTick> = Vec::new();
    let mut previous = None;
    for tick in 0..=count {
        let t = start + ((end - start) * f64::from(tick)) / f64::from(count);
        let label = write(t as i64);
        // A short date-only span lands several ticks on one day; only the first of each is kept.
        if previous.as_ref() != Some(&label) {
            ticks.push(XTick {
                x: x(t),
                label: label.clone(),
                anchor: match tick {
                    0 => "start",
                    tick if tick == count => "end",
                    _ => "middle",
                },
            });
        }
        previous = Some(label);
    }
    ticks
}

#[cfg(test)]
mod tests {
    use super::*;
    use oi_core::utils::format::{format_date, format_date_time};

    const DAY_MS: i64 = 86_400_000;
    const LABELS: TimeLabels = TimeLabels {
        date: |at| format_date(at, 0),
        date_time: |at| format_date_time(at, 0),
    };

    fn plot(points: &[(i64, f64)], width: f64) -> Option<(Vec<ChartPoint>, Plot)> {
        let points: Vec<_> = points
            .iter()
            .map(|&(taken_at, value)| ChartPoint { taken_at, value })
            .collect();
        let plot = Plot::new(&points, width, "USD", &LABELS)?;
        Some((points, plot))
    }

    #[test]
    fn there_is_nothing_to_draw_without_a_width_or_two_points() {
        assert!(plot(&[(0, 1.0), (DAY_MS, 2.0)], 0.0).is_none());
        assert!(plot(&[(0, 1.0)], 600.0).is_none());
        assert!(plot(&[], 600.0).is_none());
    }

    #[test]
    fn y_labels_stay_distinct_when_the_value_barely_moves() {
        let (_, plot) = plot(&[(0, 1520.0), (DAY_MS, 1540.0)], 600.0).unwrap();
        let mut labels: Vec<_> = plot.y_ticks.into_iter().map(|tick| tick.label).collect();
        labels.dedup();
        assert_eq!(labels.len(), 5);
    }

    #[test]
    fn x_labels_never_repeat_a_date() {
        let (_, plot) = plot(&[(0, 100.0), (DAY_MS * 5 / 2, 120.0)], 1280.0).unwrap();
        let labels: Vec<_> = plot.x_ticks.into_iter().map(|tick| tick.label).collect();
        assert_eq!(labels, ["Jan 1, 1970", "Jan 2, 1970", "Jan 3, 1970"]);
    }

    #[test]
    fn a_narrow_chart_has_fewer_dates() {
        let points = [(0, 100.0), (DAY_MS * 9, 120.0)];
        let ticks = |width| plot(&points, width).unwrap().1.x_ticks.len();
        assert_eq!(ticks(360.0), 3);
        assert_eq!(ticks(200.0), 2);
        assert_eq!(ticks(1000.0), 5);
    }

    #[test]
    fn the_pointer_finds_the_nearest_point() {
        let series = [(0, 1.0), (DAY_MS, 2.0), (DAY_MS * 4, 3.0)];
        let (points, plot) = plot(&series, 508.0).unwrap();
        assert_eq!(plot.nearest(&points, 0.0), 0);
        assert_eq!(plot.nearest(&points, 180.0), 1);
        assert_eq!(plot.nearest(&points, 400.0), 2);
        assert_eq!(plot.nearest(&points, 9000.0), 2);
    }
}
