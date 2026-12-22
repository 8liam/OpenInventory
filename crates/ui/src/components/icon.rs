use gpui::{Hsla, Svg, TimedTransformation, Transformation, prelude::*, px, svg};
use std::time::Duration;

const TURN: Duration = Duration::from_secs(1);

/// A drawing from [`crate::assets::icons`] in one colour.
pub fn icon(path: &'static str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(path)
        .size(px(size))
        .flex_none()
        .text_color(color)
}

/// An icon that turns while something is `busy`. GPUI holds it still under reduced motion.
pub fn busy_icon(icon: Svg, busy: bool) -> Svg {
    if busy {
        icon.with_timed_transformation(TimedTransformation::rotation(
            TURN,
            Transformation::default(),
        ))
    } else {
        icon
    }
}
