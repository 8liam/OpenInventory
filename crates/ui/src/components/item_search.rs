use super::button::small_button;
use super::text::text;
use super::text_field::{FieldKind, FieldOptions, TextField};
use crate::viewport::Viewport;
use gpui::{App, Context, Div, Entity, Window, div, prelude::*, px};
use oi_core::copy::common::SEARCH_PLACEHOLDER;
use oi_core::copy::tradeup::CLEAR;
use oi_core::utils::js_text::js_trim;

const WIDTH: f32 = 224.0;

/// The field for [`item_search`]. Whoever filters by it keeps it and subscribes to it.
pub fn search_field(window: &mut Window, cx: &mut Context<TextField>) -> TextField {
    let options = FieldOptions {
        placeholder: SEARCH_PLACEHOLDER.into(),
        kind: FieldKind::Search,
        ..FieldOptions::new(SEARCH_PLACEHOLDER)
    };
    TextField::new(options, "", window, cx)
}

/// What names have to contain, in lower case. Everything contains nothing.
pub fn needle(query: &str) -> String {
    js_trim(query).to_lowercase()
}

/// Searches the list below it by name. Beside a search is a button that ends it.
pub fn item_search(field: &Entity<TextField>, window: &Window, cx: &App) -> Div {
    let is_wide = Viewport::of(window).is_small_up();
    let has_text = !field.read(cx).text(cx).is_empty();
    let clear = has_text.then(|| {
        let field = field.clone();
        small_button("clear-search", CLEAR, false, cx)
            .child(text(CLEAR))
            .on_click(move |_, window, cx| {
                field.update(cx, |field, cx| field.clear(window, cx));
            })
    });
    let place = div().min_w(px(0.0)).child(field.clone());
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .mb(px(12.0))
        .child(if is_wide {
            place.flex_none().w(px(WIDTH))
        } else {
            place.flex_1()
        })
        .children(clear)
}

#[cfg(test)]
mod tests {
    use super::needle;

    #[test]
    fn a_search_ignores_case_and_the_space_around_it() {
        assert_eq!(needle("  AK-47 Red "), "ak-47 red");
        assert_eq!(needle(" \u{feff}"), "");
    }
}
