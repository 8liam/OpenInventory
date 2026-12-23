use super::config::{
    BELT_HEIGHT, DOCK_WIDTH, RIDE_MS, ROLLER_BOTTOM, ROLLER_SIDE, ROLLER_SPACING, TILE_HEIGHT,
    TILE_TOP, TILE_WIDTH,
};
use crate::components::text::{text, truncated};
use crate::platform::host;
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Bounds, Div, FontWeight, Hsla, Pixels, Window, canvas, div, fill, point, prelude::*, px,
    relative, size,
};
use oi_core::utils::format::format_integer;

/// Halvings of the search for a moment on the easing curve: finer than a pixel.
const PRECISION: usize = 20;

/// Two docks and a belt. Steam confirms each move on its own, so one tile rides at a time.
/// Decorative: the line above says the same.
pub fn conveyor(
    (from, to): (&str, &str),
    (remaining, moved): (u32, u32),
    window: &mut Window,
    cx: &App,
) -> Div {
    let colors = colors(cx);
    let dock = |name: &str, count: u32| {
        div()
            .flex()
            .flex_initial()
            .flex_col()
            .w(DOCK_WIDTH)
            .min_w(px(0.0))
            .text_size(px(11.0))
            .line_height(px(16.0))
            .text_color(colors.muted_foreground)
            .child(truncated(name.to_owned()))
            .child(
                text(format_integer(f64::from(count)))
                    .mono()
                    .tabular()
                    .type_body()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.foreground),
            )
    };
    let control = colors.control;
    let rollers = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| rollers(bounds, control, window),
    );
    let belt = div()
        .relative()
        .flex_1()
        .min_w(px(0.0))
        .h(BELT_HEIGHT)
        .overflow_hidden()
        .border_y_1()
        .border_color(control)
        .child(
            rollers
                .absolute()
                .left_0()
                .right_0()
                .bottom(ROLLER_BOTTOM)
                .h(px(ROLLER_SIDE)),
        )
        .child(tile(window, cx));
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(dock(from, remaining))
        .child(belt)
        .child(dock(to, moved).text_right())
}

fn rollers(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let mut x = bounds.left() + px((ROLLER_SPACING - ROLLER_SIDE) / 2.0);
    while x < bounds.right() {
        let roller = Bounds {
            origin: point(x, bounds.top()),
            size: size(px(ROLLER_SIDE), px(ROLLER_SIDE)),
        };
        window.paint_quad(fill(roller, color).corner_radii(px(ROLLER_SIDE / 2.0)));
        x += px(ROLLER_SPACING);
    }
}

/// What rides the belt. It waits in the middle for a user who wants less movement.
fn tile(window: &mut Window, cx: &App) -> Div {
    let colors = colors(cx);
    let (left, outside) = if cx.reduce_motion() {
        (0.5, 0.5)
    } else {
        window.request_animation_frame();
        let way = eased(phase(host(cx).now_ms(), RIDE_MS));
        (way, 1.0 - way)
    };
    div()
        .absolute()
        .top(TILE_TOP)
        .left(relative(left))
        .ml(px(-TILE_WIDTH * outside))
        .w(px(TILE_WIDTH))
        .h(TILE_HEIGHT)
        .rounded_sm()
        .border_1()
        .border_color(colors.accent_ink)
        .bg(colors.card)
}

/// How far `now` is into a movement that starts again every `period`, from 0 to 1.
#[expect(clippy::cast_precision_loss, reason = "a part of a second")]
pub fn phase(now_ms: i64, period_ms: i64) -> f32 {
    now_ms.rem_euclid(period_ms) as f32 / period_ms as f32
}

/// CSS's `cubic-bezier(0.2, 0, 0, 1)`: a quick start and a long stop.
fn eased(phase: f32) -> f32 {
    let x = |t: f32| 3.0 * (1.0 - t).powi(2) * t * 0.2 + t.powi(3);
    let y = |t: f32| 3.0 * (1.0 - t) * t.powi(2) + t.powi(3);
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..PRECISION {
        let middle = f32::midpoint(low, high);
        if x(middle) < phase {
            low = middle;
        } else {
            high = middle;
        }
    }
    y(low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_leaves_quickly_and_arrives_slowly() {
        assert!(eased(0.0) < 1e-3);
        assert!(eased(1.0) > 0.999);
        // Halfway through the time it is most of the way.
        assert!((0.85..0.95).contains(&eased(0.5)), "{}", eased(0.5));
        assert!(eased(0.25) < eased(0.5) && eased(0.5) < eased(0.75));
    }

    #[test]
    fn a_ride_starts_again_after_its_time() {
        assert!((phase(2100, 1400) - 0.5).abs() < 1e-6);
        assert!(phase(2800, 1400).abs() < 1e-6);
    }
}
