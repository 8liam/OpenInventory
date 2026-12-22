//! What the table and the grid of cards have in common around their rows.

use crate::components::panel::card;
use crate::components::text::text;
use crate::theme::{TypeScale, colors};
use gpui::{AnyElement, App, Div, Pixels, div, prelude::*, px};
use oi_core::utils::plural::format_count;
use oi_core::utils::plural_types::PluralForms;

/// The card around a long list, which takes the height the page has left.
pub fn list_frame(min_height: Pixels, cx: &App) -> Div {
    card(cx)
        .flex()
        .flex_1()
        .flex_col()
        .min_h(min_height)
        .overflow_hidden()
}

/// What a list without anything in it says.
pub fn empty_list(words: &'static str, cx: &App) -> AnyElement {
    let words = text(words).p(px(24.0));
    div()
        .flex_1()
        .child(words.text_color(colors(cx).muted_foreground))
        .into_any_element()
}

/// How many there are, below a long list.
pub fn list_footer(count: usize, forms: PluralForms, cx: &App) -> Div {
    let colors = colors(cx);
    div()
        .flex_none()
        .border_t_1()
        .border_color(colors.border)
        .px(px(16.0))
        .py(px(6.0))
        .type_xs()
        .text_color(colors.muted_foreground)
        .child(text(format_count(count, forms)))
}

/// How far a page key goes: as many rows as fit, and at least one.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a handful of rows"
)]
pub fn whole_rows(viewport: Pixels, row: Pixels) -> usize {
    ((viewport / row.max(px(1.0))).floor() as usize).max(1)
}
