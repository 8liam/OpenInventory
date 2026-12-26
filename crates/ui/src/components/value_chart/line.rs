//! The line through the points, with no more detail than there is room for.

use super::config::STRIP_WIDTH;
use oi_core::utils::smooth_path::{CurveStep, PlotPoint, monotone_curve};

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// A smooth curve through every point, from the first one on.
    Curve(Vec<CurveStep>),
    /// Straight pieces, for when several points share a pixel. A curve looks no different there, and
    /// stroking one for each hour of a year takes longer than the rest of the frame.
    Straight(Vec<PlotPoint>),
}

impl Line {
    /// `width` is how much room the points have, in px.
    pub fn through(dots: &[PlotPoint], width: f64) -> Self {
        #[expect(clippy::cast_precision_loss, reason = "a few thousand points")]
        let is_crowded = dots.len() as f64 * STRIP_WIDTH > width;
        if is_crowded {
            Self::Straight(thinned(dots))
        } else {
            Self::Curve(monotone_curve(dots))
        }
    }
}

/// The points of one strip that the line cannot do without, as places in the list.
#[derive(Clone, Copy)]
struct Strip {
    number: f64,
    first: usize,
    highest: usize,
    lowest: usize,
    last: usize,
}

/// The first, last, highest and lowest point of every strip, in their own order. The line covers the
/// same pixels with the others left out.
fn thinned(dots: &[PlotPoint]) -> Vec<PlotPoint> {
    let mut strips: Vec<Strip> = Vec::new();
    for (index, dot) in dots.iter().enumerate() {
        let number = (dot.x / STRIP_WIDTH).floor();
        let y = |index: usize| dots.get(index).map_or(dot.y, |dot| dot.y);
        match strips.last_mut().filter(|strip| strip.number == number) {
            Some(strip) => {
                strip.last = index;
                if dot.y < y(strip.highest) {
                    strip.highest = index;
                }
                if dot.y > y(strip.lowest) {
                    strip.lowest = index;
                }
            }
            None => strips.push(Strip {
                number,
                first: index,
                highest: index,
                lowest: index,
                last: index,
            }),
        }
    }
    let kept = strips.iter().flat_map(|strip| {
        let (one, other) = (strip.highest, strip.lowest);
        [strip.first, one.min(other), one.max(other), strip.last]
    });
    let mut kept: Vec<usize> = kept.collect();
    kept.dedup();
    kept.into_iter()
        .filter_map(|index| dots.get(index).copied())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dots(points: impl IntoIterator<Item = (f64, f64)>) -> Vec<PlotPoint> {
        let points = points.into_iter();
        points.map(|(x, y)| PlotPoint { x, y }).collect()
    }

    #[test]
    fn a_line_with_room_for_every_point_is_a_curve_through_them_all() {
        let dots = dots((0..10).map(|at| (f64::from(at) * 10.0, f64::from(at % 3))));
        let Line::Curve(steps) = Line::through(&dots, 90.0) else {
            panic!("the line is not a curve");
        };
        let ends: Vec<_> = steps.iter().map(|step| step.to).collect();
        assert_eq!(ends, dots[1..]);
    }

    #[test]
    fn a_crowded_line_keeps_the_ends_and_the_extremes_of_every_strip() {
        let crowded = dots([
            (0.0, 5.0),
            (0.2, 6.0),
            (0.3, 1.0),
            (0.5, 4.0),
            (0.7, 9.0),
            (0.9, 5.0),
            (1.1, 5.0),
            (1.5, 5.0),
            (2.0, 7.0),
        ]);
        let kept = dots([
            (0.0, 5.0),
            (0.3, 1.0),
            (0.7, 9.0),
            (0.9, 5.0),
            (1.1, 5.0),
            (1.5, 5.0),
            (2.0, 7.0),
        ]);
        assert_eq!(Line::through(&crowded, 2.0), Line::Straight(kept));
    }

    #[test]
    fn two_years_of_hours_never_need_more_than_four_points_a_pixel() {
        let year = dots((0..17_520).map(|hour| {
            let hour = f64::from(hour);
            (hour / 16.0, (hour * 1.7).sin() * 100.0)
        }));
        let Line::Straight(kept) = Line::through(&year, 1095.0) else {
            panic!("the line is not thinned");
        };
        assert!(kept.len() <= 4 * 1095, "{}", kept.len());
        let highest = |dots: &[PlotPoint]| dots.iter().map(|dot| dot.y).fold(f64::MAX, f64::min);
        assert_eq!(highest(&kept), highest(&year));
        assert_eq!((kept.first(), kept.last()), (year.first(), year.last()));
    }
}
