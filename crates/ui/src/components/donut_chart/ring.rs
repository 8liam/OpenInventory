//! Where each slice of the ring is.

use gpui::{Bounds, Hsla, PathBuilder, Pixels, Point, Window, point, px};
use oi_core::items::dashboard_types::Slice;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const SIDE: f32 = 168.0;
/// Of the middle of the ring, and the ring's own thickness.
const RADIUS: f32 = SIDE * 0.4;
const THICKNESS: f32 = SIDE * 0.14;
/// Between neighbouring slices; the card shows through it.
const GAP: f32 = 2.0;
/// Smallest drawn slice, as a part of the ring.
const MIN_SHARE: f32 = 0.0001;
/// Drawn in pieces no longer than this, because an arc of a whole turn has no direction.
const LONGEST_ARC: f32 = 0.45;

/// A part of the ring: where it starts and how much of the turn it takes, from the top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arc {
    pub start: f32,
    pub share: f32,
}

#[expect(clippy::cast_possible_truncation, reason = "shares of one turn")]
pub fn arcs(slices: &[Slice]) -> Vec<Arc> {
    let total: f64 = slices.iter().map(|slice| slice.value).sum();
    let mut before = 0.0;
    let arcs = slices.iter().map(|slice| {
        let start = before / total;
        before += slice.value;
        Arc {
            start: start as f32,
            share: (slice.value / total) as f32,
        }
    });
    arcs.collect()
}

/// The slice at `position`, which counts from the ring's top left corner.
pub fn slice_at(slices: &[Slice], position: Point<Pixels>) -> Option<usize> {
    let middle = SIDE / 2.0;
    let (x, y) = (
        f32::from(position.x) - middle,
        f32::from(position.y) - middle,
    );
    if (x.hypot(y) - RADIUS).abs() > THICKNESS / 2.0 {
        return None;
    }
    let turn = (y.atan2(x) + FRAC_PI_2).rem_euclid(TAU) / TAU;
    let mut arcs = arcs(slices).into_iter();
    arcs.position(|arc| (arc.start..arc.start + arc.share).contains(&turn))
}

pub fn paint_arc(arc: Arc, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let share = (arc.share - GAP / (TAU * RADIUS)).max(MIN_SHARE);
    paint(arc.start, share, color, bounds, window);
}

pub fn paint_ring(color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    paint(0.0, 1.0, color, bounds, window);
}

fn paint(start: f32, share: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let at = |turn: f32| {
        let angle = turn * TAU - FRAC_PI_2;
        bounds.center() + point(px(RADIUS * angle.cos()), px(RADIUS * angle.sin()))
    };
    let mut path = PathBuilder::stroke(px(THICKNESS));
    path.move_to(at(start));
    let mut drawn = 0.0;
    while drawn < share {
        drawn = (drawn + LONGEST_ARC).min(share);
        let radii = point(px(RADIUS), px(RADIUS));
        path.arc_to(radii, px(0.0), false, true, at(start + drawn));
    }
    match path.build() {
        Ok(path) => window.paint_path(path, color),
        Err(error) => tracing::error!(%error, "a slice was not drawn"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slices(values: &[f64]) -> Vec<Slice> {
        let slice = |&value: &f64| Slice {
            label: String::new(),
            value,
            count: 1,
            color: None,
        };
        values.iter().map(slice).collect()
    }

    fn found(values: &[f64], x: f32, y: f32) -> Option<usize> {
        slice_at(&slices(values), point(px(x), px(y)))
    }

    #[test]
    fn slices_follow_each_other_clockwise_from_the_top() {
        // A quarter, a quarter and a half: top right, bottom right, the left side.
        let values = [1.0, 1.0, 2.0];
        assert_eq!(found(&values, 131.0, 37.0), Some(0));
        assert_eq!(found(&values, 131.0, 131.0), Some(1));
        assert_eq!(found(&values, 17.0, 84.0), Some(2));
    }

    #[test]
    fn neither_the_middle_nor_the_corners_are_a_slice() {
        assert_eq!(found(&[1.0], 84.0, 84.0), None);
        assert_eq!(found(&[1.0], 2.0, 2.0), None);
        assert_eq!(found(&[1.0], 84.0, 17.0), Some(0));
    }
}
