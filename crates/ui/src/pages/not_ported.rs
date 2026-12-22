use crate::components::page_header::page_title;
use crate::components::panel::card;
use crate::components::text::paragraph;
use crate::state::Route;
use gpui::{App, Div, div, prelude::*, px};

/// What a page shows until somebody ports it.
pub fn not_ported(route: Route, cx: &App) -> Div {
    let words = format!(
        "{} is not part of this preview yet. The Dashboard is.",
        route.label()
    );
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(page_title(route.label(), None, cx))
        .child(card(cx).p(px(16.0)).child(paragraph(words, None)))
}
