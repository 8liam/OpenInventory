use super::button::small_button;
use super::icon::icon;
use super::panel::card;
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::theme::{TypeScale, colors};
use gpui::{
    App, ClickEvent, Div, FontWeight, Role, SharedString, Stateful, Window, div, prelude::*, px,
};

const ICON_SIZE: f32 = 16.0;
const FILTERED_ICON_SIZE: f32 = 18.0;
const BODY_WIDTH: f32 = 384.0;

/// A section with nothing to show, and why, so that empty does not look broken.
pub fn empty_state(
    drawing: &'static str,
    title: impl Into<SharedString>,
    body: impl Into<SharedString>,
    cx: &App,
) -> Div {
    let colors = colors(cx);
    let title = paragraph(title, None);
    let body = paragraph(body, None).mt(px(2.0));
    let words = div()
        .min_w(px(0.0))
        .child(title.type_title().font_weight(FontWeight::SEMIBOLD))
        .child(body.type_xs().text_color(colors.muted_foreground));
    div()
        .flex()
        .flex_none()
        .items_start()
        .gap(px(12.0))
        .border_t_1()
        .border_color(colors.border_strong)
        .pt(px(16.0))
        .pb(px(4.0))
        .child(icon(drawing, ICON_SIZE, colors.muted_foreground).mt(px(2.0)))
        .child(words)
}

/// The filters hid every row. The button is the one press that brings them back.
pub fn filtered_empty(
    title: impl Into<SharedString>,
    body: impl Into<SharedString>,
    action: impl Into<SharedString>,
    on_action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let muted = colors(cx).muted_foreground;
    let (title, action) = (title.into(), action.into());
    let button = small_button("filtered-empty-action", action.clone(), false, cx);
    card(cx)
        .id("filtered-empty")
        .role(Role::Status)
        .aria_label(title.clone())
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .px(px(24.0))
        .py(px(40.0))
        .text_center()
        .child(icon(icons::SEARCH_EMPTY, FILTERED_ICON_SIZE, muted))
        .child(paragraph(title, None).font_weight(FontWeight::MEDIUM))
        .child(paragraph(body, Some(px(BODY_WIDTH))).text_color(muted))
        .child(button.mt(px(8.0)).on_click(on_action).child(text(action)))
}
