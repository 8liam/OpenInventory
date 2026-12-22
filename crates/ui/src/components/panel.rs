use super::text::text;
use crate::theme::colors;
use gpui::{App, Div, FontWeight, SharedString, div, prelude::*, px};

/// The surface cards are made of.
pub fn card(cx: &App) -> Div {
    let colors = colors(cx);
    div()
        .rounded_lg()
        .border_1()
        .border_color(colors.border)
        .bg(colors.card)
}

pub fn panel_title(title: impl Into<SharedString>) -> Div {
    text(title).font_weight(FontWeight::SEMIBOLD)
}

/// A card with its title.
pub fn panel(title: impl Into<SharedString>, body: impl IntoElement, cx: &App) -> Div {
    card(cx)
        .flex()
        .flex_col()
        .child(div().px(px(16.0)).pt(px(14.0)).child(panel_title(title)))
        .child(div().p(px(16.0)).pt(px(12.0)).child(body))
}
