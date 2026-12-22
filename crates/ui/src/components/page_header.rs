use super::icon::icon;
use super::logo::TIGHT;
use super::spaced_text::spaced;
use super::text::{paragraph, truncated};
use crate::assets::icons;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{App, Div, FontWeight, Role, SharedString, Stateful, Window, div, prelude::*, px};

const ICON_SIZE: f32 = 12.0;

fn account_chip(name: &str) -> String {
    format!("Account: {name}")
}

/// The page's name, with the one account it is about beside it when there are several.
pub fn page_title(title: &'static str, account: Option<SharedString>, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let chip = account.map(|account| {
        div()
            .flex()
            .min_w(px(0.0))
            .items_center()
            .gap(px(4.0))
            .rounded_full()
            .border_1()
            .border_color(colors.border)
            .bg(colors.card)
            .px(px(8.0))
            .py(px(2.0))
            .type_xs()
            .text_color(colors.muted_foreground)
            .child(icon(icons::USER, ICON_SIZE, colors.muted_foreground))
            .child(truncated(account_chip(&account)))
    });
    div()
        .id("page-title")
        .role(Role::Heading)
        .aria_level(1)
        .aria_label(title)
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(10.0))
        .gap_y(px(4.0))
        .child(
            spaced(title, TIGHT)
                .type_lg()
                .font_weight(FontWeight::SEMIBOLD),
        )
        .children(chip)
}

pub fn page_header(
    title: Stateful<Div>,
    description: String,
    actions: impl IntoIterator<Item = gpui::AnyElement>,
    window: &Window,
    cx: &App,
) -> Div {
    let colors = colors(cx);
    let actions: Vec<_> = actions.into_iter().collect();
    // An empty row would still take a line of its own in a narrow window.
    let actions = (!actions.is_empty()).then(|| {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .when(!Viewport::of(window).is_small_up(), |row| row.w_full())
            .children(actions)
    });
    div()
        .flex()
        .flex_none()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap(px(12.0))
        .child(
            div().min_w(px(0.0)).child(title).child(
                paragraph(description, None)
                    .mt(px(2.0))
                    .type_xs()
                    .text_color(colors.muted_foreground),
            ),
        )
        .children(actions)
}
