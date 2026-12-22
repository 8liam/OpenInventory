use super::button::small_button;
use super::icon::{busy_icon, icon};
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::theme::{TypeScale, colors};
use gpui::{
    App, ClickEvent, Div, FontWeight, Role, SharedString, Stateful, Window, div, prelude::*, px,
};

pub const TITLE: &str = "Couldn't load this page";
pub const RETRY: &str = "Try again";
pub const RETRYING: &str = "Retrying…";
const ICON_SIZE: f32 = 12.0;

/// The ruled band under the page's title that says what went wrong, with the way out at its end.
pub fn band(id: &'static str, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Alert)
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .border_y_1()
        .border_color(colors(cx).border_strong)
        .py(px(12.0))
}

/// A button that says so while it retries, and does nothing then.
pub fn retry_button(
    id: impl Into<gpui::ElementId>,
    busy: bool,
    on_retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let label = if busy { RETRYING } else { RETRY };
    let arrow = icon(icons::REFRESH, ICON_SIZE, colors(cx).foreground);
    small_button(id, label, busy, cx)
        .child(busy_icon(arrow, busy))
        .child(text(label))
        .when(!busy, |button| button.on_click(on_retry))
}

/// What went wrong, in one sentence next to what it is about.
pub fn failure_note(id: &'static str, message: SharedString, cx: &App) -> Stateful<Div> {
    paragraph(message.clone(), None)
        .id(id)
        .role(Role::Alert)
        .aria_label(message)
        .type_sm()
        .text_color(colors(cx).destructive)
}

/// A failed load: what went wrong and a way to try again, in place of an endless skeleton.
pub fn load_error(
    message: SharedString,
    retrying: bool,
    on_retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    titled_error(TITLE, message, retrying, on_retry, cx)
}

/// [`load_error`] for something other than the page.
pub fn titled_error(
    title: &'static str,
    message: SharedString,
    retrying: bool,
    on_retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    band("load-error", cx)
        .aria_label(message.clone())
        .child(
            div()
                .min_w(px(0.0))
                .child(text(title).font_weight(FontWeight::MEDIUM))
                .child(
                    paragraph(message, None)
                        .mt(px(2.0))
                        .text_color(colors(cx).destructive),
                ),
        )
        .child(retry_button("retry-load", retrying, on_retry, cx))
}
