use crate::assets::icons;
use crate::components::icon::icon;
use crate::components::spaced_text::spaced;
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, FontWeight, div, prelude::*, px};
use oi_core::copy::brand;

const MARK_SIZE: f32 = 24.0;
/// `tracking-tight`, for titles too.
pub const TIGHT: f32 = -0.025;

pub fn logo(with_name: bool, cx: &App) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .type_title()
        .font_weight(FontWeight::SEMIBOLD)
        .child(icon(icons::LOGO, MARK_SIZE, colors(cx).accent_ink))
        .when(with_name, |logo| logo.child(spaced(brand::NAME, TIGHT)))
}
