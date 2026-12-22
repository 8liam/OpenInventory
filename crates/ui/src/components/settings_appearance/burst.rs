use super::flashbang::hex;
use crate::assets::icons;
use crate::components::icon::icon;
use crate::components::svg_picture::SvgPicture;
use crate::theme::Colors;
use gpui::{
    Animation, AnimationExt, App, Div, ElementId, Hsla, Pixels, SharedString, Svg,
    TimedTransformation, Transformation, div, prelude::*, px,
};
use std::f32::consts::TAU;
use std::time::Duration;

pub const SIDE: Pixels = px(132.0);
const TURN: Duration = Duration::from_secs(14);
const PULSE: Duration = Duration::from_millis(2600);
const RAY_OPACITY: f32 = 0.85;
/// The glow's part of the burst's side.
const CORE_SHARE: f32 = 80.0 / 150.0;
/// Its size and its opacity at both ends of a pulse.
const SCALE: (f32, f32) = (0.9, 1.08);
const OPACITY: (f32, f32) = (0.85, 1.0);

/// The glow in the middle: a white heart, then the accent, then the primary, fading out.
pub fn core(colors: &Colors) -> SharedString {
    let paint = |color: Hsla| hex(color.into());
    let (accent, primary) = (paint(colors.accent), paint(colors.primary));
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 80 80"><defs><radialGradient id="glow"><stop offset="0" stop-color="#ffffff"/><stop offset=".35" stop-color="{accent}" stop-opacity=".85"/><stop offset=".7" stop-color="{primary}" stop-opacity=".35"/><stop offset="1" stop-color="{primary}" stop-opacity="0"/></radialGradient></defs><circle cx="40" cy="40" r="40" fill="url(#glow)"/></svg>"##
    )
    .into()
}

fn rays(drawing: &'static str, color: Hsla) -> Svg {
    icon(drawing, f32::from(SIDE), color.opacity(RAY_OPACITY))
        .absolute()
        .inset_0()
        // GPUI holds it still under reduced motion.
        .with_timed_transformation(TimedTransformation::rotation(
            TURN,
            Transformation::default(),
        ))
}

/// From the small end of a pulse to the large one and back, as `phase` goes from 0 to 1.
fn between((small, large): (f32, f32), phase: f32) -> f32 {
    let height = (1.0 - (phase * TAU).cos()) / 2.0;
    small + (large - small) * height
}

fn glow(core: SharedString, scale: f32, opacity: f32) -> Div {
    let side = SIDE * CORE_SHARE;
    let shown = side * scale;
    div()
        .absolute()
        .left((SIDE - shown) / 2.0)
        .top((SIDE - shown) / 2.0)
        .size(shown)
        .opacity(opacity)
        .child(SvgPicture::new("core", core, side, side))
}

/// The flash of a flashbang that goes off, behind the chosen theme's.
pub fn burst(id: impl Into<ElementId>, core: &SharedString, colors: &Colors, cx: &App) -> Div {
    let burst = div()
        .relative()
        .size(SIDE)
        .child(rays(icons::FLASH_RAYS_LONG, colors.primary))
        .child(rays(icons::FLASH_RAYS_SHORT, colors.accent));
    if cx.reduce_motion() {
        return burst.child(glow(core.clone(), 1.0, 1.0));
    }
    let core = core.clone();
    burst.child(div().absolute().inset_0().with_animation(
        id,
        Animation::new(PULSE).repeat(),
        move |place, phase| {
            place.child(glow(
                core.clone(),
                between(SCALE, phase),
                between(OPACITY, phase),
            ))
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::{SCALE, between};

    #[test]
    fn a_pulse_starts_small_and_is_largest_halfway() {
        assert!((between(SCALE, 0.0) - 0.9).abs() < 1e-6);
        assert!((between(SCALE, 0.5) - 1.08).abs() < 1e-6);
        assert!((between(SCALE, 1.0) - 0.9).abs() < 1e-6);
    }
}
