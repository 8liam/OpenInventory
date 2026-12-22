use super::text::text;
use crate::theme::{Colors, Theme, TypeScale};
use gpui::{App, Div, Hsla, Pixels, Role, SharedString, Stateful, div, prelude::*, px, relative};
use oi_core::items::float_bar::{band_width, clamp_to_scale, float_position, float_range_span};
use oi_core::items::float_bar_config::WEAR_BANDS;
use oi_core::items::float_bar_types::BarSpan;
use std::f32::consts::SQRT_2;

const LABEL: &str = "Float";
const HEIGHT: Pixels = px(12.0);
const MARKER_WIDTH: Pixels = px(3.0);
/// How far the marker sticks out above and below.
const MARKER_REACH: Pixels = px(6.0);
const LABEL_SIZE: Pixels = px(10.0);
const LABEL_LINE: Pixels = px(12.0);
/// The hatching outside the skin's own range: how wide a line is, and the room between two. GPUI
/// measures both along the edge of the box, which the lines cross at 45 degrees.
const HATCH: (f32, f32) = (SQRT_2, 4.0 * SQRT_2);

/// A part of the bar, from oi-core's percentages.
#[expect(clippy::cast_possible_truncation, reason = "0 to 100")]
fn part(percent: f64) -> gpui::DefiniteLength {
    relative((percent / 100.0) as f32)
}

/// The wear scale from 0 to 1 in its five zones, with the skin's own range shaded and the float
/// marked. `value_text` is the float as it is read out.
pub fn float_bar(
    value: f64,
    (min_wear, max_wear): (Option<f64>, Option<f64>),
    value_text: impl Into<SharedString>,
    cx: &App,
) -> Div {
    let theme = cx.global::<Theme>();
    let (colors, fills) = (theme.colors, theme.wear_fills());
    let range = float_range_span(min_wear, max_wear);
    let value = clamp_to_scale(value);
    let track = div()
        .id("float")
        .role(Role::Meter)
        .aria_label(LABEL)
        .aria_min_numeric_value(0.0)
        .aria_max_numeric_value(1.0)
        .aria_numeric_value(value)
        .aria_value(value_text)
        .relative()
        .w_full()
        .h(HEIGHT)
        .child(zones(fills))
        .children(range.into_iter().flat_map(|range| outside(range, colors)))
        .children(range.map(|range| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(part(range.start))
                .w(part(range.end - range.start))
                .border_l_1()
                .border_r_1()
                .border_color(colors.foreground)
        }))
        .child(marker(value, colors));
    let names = WEAR_BANDS.iter().map(|band| {
        text(band.short)
            .flex_none()
            .w(part(band_width(band)))
            .overflow_hidden()
            .text_center()
    });
    div().flex().flex_col().gap(px(4.0)).child(track).child(
        div()
            .flex()
            .w_full()
            .mono()
            .text_size(LABEL_SIZE)
            .line_height(LABEL_LINE)
            .text_color(colors.muted_foreground)
            .children(names),
    )
}

fn zones(fills: [Hsla; WEAR_BANDS.len()]) -> Div {
    let zones = WEAR_BANDS.iter().zip(fills).map(|(band, fill)| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(part(float_position(band.min)))
            .w(part(band_width(band)))
            // The hairline between two zones is what is behind them.
            .pr(px(1.0))
            .child(div().size_full().bg(fill))
    });
    div().absolute().inset_0().children(zones)
}

/// The floats this skin cannot have, on both sides of its range.
fn outside(range: BarSpan, colors: Colors) -> [Stateful<Div>; 2] {
    let (line, space) = HATCH;
    let side = |id: &'static str| {
        let hatched = gpui::pattern_slash(colors.control, line, space);
        div()
            .id(id)
            .absolute()
            .top_0()
            .bottom_0()
            .bg(colors.card)
            .child(div().size_full().bg(hatched))
    };
    [
        side("below").left_0().w(part(range.start)),
        side("above").right_0().w(part(100.0 - range.end)),
    ]
}

fn marker(value: f64, colors: Colors) -> Div {
    div()
        .absolute()
        .top(-MARKER_REACH)
        .bottom(-MARKER_REACH)
        .left(part(float_position(value)))
        .ml(-MARKER_WIDTH / 2.0)
        .w(MARKER_WIDTH)
        .border_l_1()
        .border_r_1()
        .border_color(colors.card)
        .bg(colors.foreground)
}
