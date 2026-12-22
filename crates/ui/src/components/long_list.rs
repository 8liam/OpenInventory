//! What the table and the grid of cards have in common around their rows.

use crate::components::bring_into_view::follows_focus;
use crate::components::panel::card;
use crate::components::scroll_region::keeps_wheel;
use crate::components::scrollbar::ScrollArea;
use crate::components::text::text;
use crate::theme::{TypeScale, colors};
use gpui::{
    AnyElement, App, Axis, Bounds, Canvas, Div, InteractiveElement, Pixels, canvas, div,
    prelude::*, px, size,
};
use oi_core::utils::plural::format_count;
use oi_core::utils::plural_types::PluralForms;
use std::cell::Cell;
use std::rc::Rc;

/// The card around a long list, which takes the height the page has left.
pub fn list_frame(min_height: Pixels, cx: &App) -> Div {
    card(cx)
        .flex()
        .flex_1()
        .flex_col()
        .min_h(min_height)
        .overflow_hidden()
}

/// Has the rows, which scroll in `area`, go before the page with the wheel and with the focus.
pub fn list_body<E: InteractiveElement + ParentElement>(body: E, area: ScrollArea) -> E {
    follows_focus(keeps_wheel(body, area.clone()), area, Axis::Vertical)
}

/// Notes in every frame where the element around it is.
pub fn place_of(place: &Rc<Cell<Bounds<Pixels>>>) -> Canvas<()> {
    let place = Rc::clone(place);
    let measure = canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| {});
    measure.absolute().inset_0()
}

/// What has to be in view while the keyboard is on `row`, one of the rows that show in `view`. After
/// the last one that is the footer too: no key goes any further. A row the wheel took out of view
/// stays there, and the top of the list stands in for it.
pub fn keyboard_place(
    row: Option<Bounds<Pixels>>,
    row_height: Pixels,
    view: Bounds<Pixels>,
    footer_end: Option<Pixels>,
) -> Bounds<Pixels> {
    let shown = row.map(|row| row.intersect(&view));
    let shown = shown.filter(|shown| shown.size.height > px(0.0));
    let Some(mut place) = shown else {
        let height = row_height.min(view.size.height);
        return Bounds {
            origin: view.origin,
            size: size(view.size.width, height),
        };
    };
    if let Some(end) = footer_end {
        place.size.height = end - place.top();
    }
    place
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
