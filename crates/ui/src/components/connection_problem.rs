use super::button::primary_button;
use super::icon::icon;
use super::logo::{TIGHT, logo};
use super::panel::card;
use super::spaced_text::spaced;
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Entity, FontWeight, Pixels, SharedString, div, prelude::*, px};

const TITLE: &str = "Can't reach the OpenInventory server";
const BODY: &str =
    "The page couldn't open its live connection. Check that the server is running, then try again.";
const RETRY: &str = "Try again";
const ICON_SIZE: f32 = 14.0;
const CARD_WIDTH: Pixels = px(384.0);

/// One card in the middle of an otherwise empty window, under the logo and above a `note`.
pub fn lone_card(card: Div, note: Option<&'static str>, cx: &App) -> Div {
    let note = note.map(|note| {
        paragraph(note, None)
            .mt(px(16.0))
            .type_xs()
            .text_center()
            .text_color(colors(cx).muted_foreground)
    });
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .child(
            div()
                .w_full()
                .max_w(CARD_WIDTH)
                .child(logo(true, cx).type_lg().justify_center().mb(px(32.0)))
                .child(card.p(px(24.0)))
                .children(note),
        )
}

pub fn lone_title(title: impl Into<SharedString>) -> Div {
    spaced(title, TIGHT)
        .type_title()
        .font_weight(FontWeight::SEMIBOLD)
}

/// First load failed: say why instead of showing a skeleton for ever, and offer the fix.
pub fn connection_problem(app: &Entity<AppState>, cx: &App) -> Div {
    let colors = colors(cx);
    let app = app.clone();
    let card = card(cx)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icon(icons::UNPLUG, ICON_SIZE, colors.destructive))
                .child(lone_title(TITLE)),
        )
        .child(
            paragraph(BODY, None)
                .mt(px(6.0))
                .text_color(colors.muted_foreground),
        )
        .child(
            primary_button("retry-connection", RETRY, false, cx)
                .mt(px(20.0))
                .w_full()
                .child(icon(icons::REFRESH, ICON_SIZE, colors.primary_foreground))
                .child(text(RETRY))
                .on_click(move |_, _, cx| app.update(cx, AppState::retry_connection)),
        );
    lone_card(card, None, cx)
}
