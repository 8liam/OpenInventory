use super::ring::{SIDE, arcs, paint_arc, paint_ring};
use crate::components::figures::Figures;
use crate::components::skeleton::Skeleton;
use crate::components::spaced_text::spaced;
use crate::components::text::{text, truncated};
use crate::theme::{Theme, TypeScale};
use gpui::{
    App, Bounds, Div, Hsla, Pixels, Role, SharedString, Stateful, canvas, div, prelude::*, px,
};
use oi_core::items::dashboard_types::Slice;
use oi_core::utils::format::format_percent_plain;
use std::cell::Cell;
use std::rc::Rc;

/// Other slices fade to this while one is highlighted, so the highlighted one keeps its colour.
const DIMMED_OPACITY: f32 = 0.45;
const FIGURE_SIZE: Pixels = px(20.0);
const FIGURE_LINE: Pixels = px(28.0);
const FIGURE_TRACKING: f32 = -0.03;

/// What the middle of the ring says while no slice is highlighted, and how it writes the values.
#[derive(Clone, Copy)]
pub struct Readout<'a> {
    pub total_label: &'static str,
    pub figures: Figures<'a>,
}

/// Share-of-value donut. The middle shows the total, or the highlighted slice. `place` learns
/// where the ring is drawn, for the pointer.
pub fn donut_chart(
    slices: &[Slice],
    highlight: Option<&str>,
    readout: Readout<'_>,
    place: Rc<Cell<Bounds<Pixels>>>,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.global::<Theme>();
    let muted = theme.colors.muted_foreground;
    let colors = slices.iter().map(|slice| {
        let color = theme.chart_color(slice.color.as_deref());
        let is_dimmed = highlight.is_some_and(|label| label != slice.label);
        color.opacity(if is_dimmed { DIMMED_OPACITY } else { 1.0 })
    });
    let ring: Vec<(_, Hsla)> = arcs(slices).into_iter().zip(colors).collect();
    let total: f64 = slices.iter().map(|slice| slice.value).sum();
    let highlighted = slices
        .iter()
        .find(|slice| highlight == Some(slice.label.as_str()));
    let (label, value) = match highlighted {
        Some(slice) => (slice.label.clone().into(), slice.value),
        None => (SharedString::new_static(readout.total_label), total),
    };
    let figure = spaced(readout.figures.format(value), FIGURE_TRACKING)
        .figure()
        .text_size(FIGURE_SIZE)
        .line_height(FIGURE_LINE);
    let share = highlighted.map(|slice| {
        text(format_percent_plain(slice.value / total))
            .type_xs()
            .tabular()
            .text_color(muted)
    });
    let middle = div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .px(px(32.0))
        .child(truncated(label).max_w_full().type_xs().text_color(muted))
        .child(figure)
        .children(share);
    let picture = canvas(
        move |bounds, _, _| place.set(bounds),
        move |bounds, (), window, _| {
            for (arc, color) in ring {
                paint_arc(arc, color, bounds, window);
            }
        },
    );
    div()
        .id("donut")
        .role(Role::Image)
        .aria_label(readout.total_label)
        .relative()
        .size(px(SIDE))
        .child(picture.absolute().size_full())
        .child(middle)
}

/// A ring the size of the real one, so nothing moves when the data arrives.
pub fn donut_skeleton(skeleton: Skeleton) -> impl IntoElement + use<> {
    let color = skeleton.color();
    let picture = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint_ring(color, bounds, window),
    );
    picture.size(px(SIDE))
}
