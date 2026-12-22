use crate::platform::host;
use crate::theme::colors;
use gpui::{App, Div, IntoElement, Pixels, Role, Stateful, Window, div, prelude::*, px};
use oi_core::copy::common::LOADING;
use std::f32::consts::TAU;

const PULSE_MS: i64 = 1400;
/// The skeleton's opacity in the middle of a pulse.
const LOWEST: f32 = 0.45;
/// The corners of a block that does not name its own.
const RADIUS: Pixels = px(4.0);

/// How a loading view draws its placeholders in this frame. Taken once per view, so that all of
/// them pulse together.
#[derive(Clone, Copy)]
pub struct Skeleton {
    color: gpui::Hsla,
}

impl Skeleton {
    /// Asks for the next frame too, unless the user wants less movement.
    pub fn of(window: &mut Window, cx: &App) -> Self {
        let color = colors(cx).skeleton;
        if cx.reduce_motion() {
            return Self { color };
        }
        window.request_animation_frame();
        Self {
            color: color.opacity(opacity_at(host(cx).now_ms())),
        }
    }

    pub fn color(self) -> gpui::Hsla {
        self.color
    }

    pub fn block(self, width: Pixels, height: Pixels) -> Div {
        div()
            .flex_none()
            .w(width)
            .h(height)
            .rounded(RADIUS)
            .bg(self.color)
    }
}

/// Tells screen readers that what is inside still loads. The placeholders say nothing themselves.
pub fn loading_region(content: impl IntoElement) -> Stateful<Div> {
    div()
        .id("loading")
        .role(Role::Status)
        .aria_label(LOADING)
        .flex()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .child(content)
}

#[expect(clippy::cast_precision_loss, reason = "a part of one pulse")]
fn opacity_at(now_ms: i64) -> f32 {
    let phase = now_ms.rem_euclid(PULSE_MS) as f32 / PULSE_MS as f32;
    let depth = (1.0 - (phase * TAU).cos()) / 2.0;
    1.0 - (1.0 - LOWEST) * depth
}

#[cfg(test)]
mod tests {
    use super::opacity_at;

    #[test]
    fn a_pulse_starts_full_and_is_faintest_halfway() {
        assert!((opacity_at(0) - 1.0).abs() < 1e-6);
        assert!((opacity_at(700) - 0.45).abs() < 1e-6);
        assert!((opacity_at(1400) - 1.0).abs() < 1e-6);
    }
}
