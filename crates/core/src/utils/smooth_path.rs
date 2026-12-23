use std::fmt::Write;

use super::js_number::{to_fixed, to_js_string};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotPoint {
    pub x: f64,
    pub y: f64,
}

const DECIMALS: usize = 1;
/// Tangents longer than this, relative to the slope, could overshoot (Fritsch–Carlson).
const MAX_TANGENT: f64 = 3.0;

/// One gap between two samples.
struct Segment {
    from: PlotPoint,
    to: PlotPoint,
    slope: f64,
}

/// One cubic Bézier piece of a curve, from where the last one ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveStep {
    pub control_from: PlotPoint,
    pub control_to: PlotPoint,
    pub to: PlotPoint,
}

/// The pieces between the points as a monotone cubic (Fritsch–Carlson): smooth like a spline but
/// never overshoots between samples, so the line cannot dip below a value it never had.
pub fn monotone_curve(points: &[PlotPoint]) -> Vec<CurveStep> {
    let segments: Vec<Segment> = points
        .iter()
        .zip(points.iter().skip(1))
        .map(|(&from, &to)| Segment {
            from,
            to,
            slope: if to.x == from.x {
                0.0
            } else {
                (to.y - from.y) / (to.x - from.x)
            },
        })
        .collect();
    let tangents = tangents(&segments);
    segments
        .iter()
        .zip(tangents.windows(2))
        .filter_map(|(segment, ends)| {
            let &[start, end] = ends else { return None };
            let Segment { from, to, .. } = *segment;
            let step = (to.x - from.x) / 3.0;
            Some(CurveStep {
                control_from: PlotPoint {
                    x: from.x + step,
                    y: from.y + step * start,
                },
                control_to: PlotPoint {
                    x: to.x - step,
                    y: to.y - step * end,
                },
                to,
            })
        })
        .collect()
}

/// [`monotone_curve`] as an SVG path.
pub fn monotone_path(points: &[PlotPoint]) -> String {
    let Some(first) = points.first() else {
        return String::new();
    };
    if points.len() == 1 {
        return format!("M{},{}", to_js_string(first.x), to_js_string(first.y));
    }
    let mut path = format!("M{}", coordinates(*first));
    for step in monotone_curve(points) {
        // Writing to a `String` cannot fail.
        let _ = write!(
            path,
            " C{} {} {}",
            coordinates(step.control_from),
            coordinates(step.control_to),
            coordinates(step.to),
        );
    }
    path
}

fn coordinates(PlotPoint { x, y }: PlotPoint) -> String {
    format!("{},{}", to_fixed(x, DECIMALS), to_fixed(y, DECIMALS))
}

/// The slope of the curve at each sample.
fn tangents(segments: &[Segment]) -> Vec<f64> {
    let slope_at = |index: usize| segments.get(index).map_or(0.0, |segment| segment.slope);
    let mut tangents = vec![slope_at(0)];
    tangents.extend(segments.windows(2).map(|pair| {
        let &[Segment { slope: before, .. }, Segment { slope: after, .. }] = pair else {
            return 0.0;
        };
        if before * after <= 0.0 {
            0.0
        } else {
            (before + after) / 2.0
        }
    }));
    tangents.push(slope_at(segments.len().saturating_sub(1)));

    for (index, segment) in segments.iter().enumerate() {
        let Some([start, end]) = tangents.get_mut(index..index + 2) else {
            continue;
        };
        let slope = segment.slope;
        if slope == 0.0 {
            (*start, *end) = (0.0, 0.0);
            continue;
        }
        let (a, b) = (*start / slope, *end / slope);
        let magnitude = a.hypot(b);
        if magnitude > MAX_TANGENT {
            *start = ((MAX_TANGENT * a) / magnitude) * slope;
            *end = ((MAX_TANGENT * b) / magnitude) * slope;
        }
    }
    tangents
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(coordinates: &[(f64, f64)]) -> Vec<PlotPoint> {
        coordinates
            .iter()
            .map(|&(x, y)| PlotPoint { x, y })
            .collect()
    }

    /// Pulls every number out of an SVG path string.
    fn numbers(path: &str) -> Vec<f64> {
        path.split(|c: char| !(c.is_ascii_digit() || c == '-' || c == '.'))
            .filter(|text| !text.is_empty())
            .map(|text| text.parse().unwrap())
            .collect()
    }

    #[test]
    fn no_points_yields_an_empty_path_and_one_point_a_bare_move() {
        assert_eq!(monotone_path(&[]), "");
        assert_eq!(monotone_path(&points(&[(3.0, 4.0)])), "M3,4");
    }

    #[test]
    fn two_points_draw_one_segment_ending_at_the_last_point() {
        let path = monotone_path(&points(&[(0.0, 10.0), (30.0, 20.0)]));
        assert!(path.starts_with("M0.0,10.0 C"));
        assert!(path.ends_with(" 30.0,20.0"));
        assert_eq!(path.matches('C').count(), 1);
    }

    #[test]
    fn one_cubic_segment_per_gap_and_every_sample_is_passed_through() {
        let samples = points(&[(0.0, 5.0), (10.0, 8.0), (20.0, 2.0), (40.0, 9.0)]);
        let path = monotone_path(&samples);
        assert_eq!(path.matches('C').count(), samples.len() - 1);
        for PlotPoint { x, y } in samples {
            assert!(path.contains(&format!("{x:.1},{y:.1}")));
        }
    }

    #[test]
    fn control_points_stay_between_neighbouring_sample_values() {
        // A sharp step is where an ordinary spline would ring below 0 / above 100.
        let path = monotone_path(&points(&[
            (0.0, 0.0),
            (10.0, 0.0),
            (20.0, 100.0),
            (30.0, 100.0),
        ]));
        // x coordinates are 0..30; y coordinates must stay in 0..100. Both fit one bound.
        for n in numbers(&path) {
            assert!(
                (0.0..=100.0).contains(&n),
                "value {n} escaped the data range"
            );
        }
    }

    #[test]
    fn flat_runs_stay_flat_and_duplicate_x_does_not_produce_nan() {
        let flat = monotone_path(&points(&[(0.0, 7.0), (5.0, 7.0), (10.0, 7.0)]));
        // Numbers alternate x, y, so the odd positions are the y coordinates.
        assert!(numbers(&flat).iter().skip(1).step_by(2).all(|&y| y == 7.0));
        let duplicate_x = monotone_path(&points(&[(0.0, 1.0), (0.0, 5.0), (10.0, 6.0)]));
        assert!(!duplicate_x.contains("NaN") && !duplicate_x.contains("Infinity"));
    }
}
