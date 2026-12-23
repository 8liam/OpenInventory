use super::button::pressable;
use super::icon::icon;
use super::scroll_region::{rest_of_page, scrollable, scrollable_row};
use super::text::text;
use crate::assets::icons;
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Div, FocusHandle, FontWeight, Hsla, Pixels, Role, ScrollHandle, Stateful, div,
    linear_color_stop, linear_gradient, point, prelude::*, px,
};
use std::rc::Rc;

/// A card's width while the units are in a row.
pub const CARD_WIDTH: Pixels = px(256.0);
/// The width of the units while they are in a column.
pub const COLUMN_WIDTH: Pixels = px(288.0);
const GAP: f32 = 8.0;
/// Cards may be this much outside and still count as in view.
const TOLERANCE: f32 = 2.0;
/// How far the fading edges reach.
const FADE_AFTER: Pixels = px(104.0);
const FADE_BEFORE: Pixels = px(40.0);
const ICON_SIZE: f32 = 14.0;
const BUTTON_HEIGHT: Pixels = px(28.0);
const LABEL: &str = "Storage units";

/// The cards that are not whole at each end of the row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CutOff {
    before: usize,
    after: usize,
}

/// Where a card ends in the row, from its start.
#[expect(clippy::cast_precision_loss, reason = "a number of storage units")]
fn end(index: usize) -> f32 {
    index as f32 * (f32::from(CARD_WIDTH) + GAP) + f32::from(CARD_WIDTH)
}

/// Every card is as wide as the others, so nothing has to be measured.
fn cut_off(count: usize, scrolled: f32, width: f32) -> CutOff {
    let after = (0..count).filter(|index| end(*index) > scrolled + width + TOLERANCE);
    let before = (0..count)
        .filter(|index| end(*index) - f32::from(CARD_WIDTH) < scrolled - TOLERANCE)
        .filter(|index| end(*index) <= scrolled + width + TOLERANCE);
    CutOff {
        before: before.count(),
        after: after.count(),
    }
}

/// The units beside their contents, or in a row above them when there is no room. A row that goes
/// on fades at that end, with a button that says how many more units there are.
pub struct UnitStrip {
    pub cards: Vec<Stateful<Div>>,
    /// The focus of each card.
    pub focus: Rc<[FocusHandle]>,
    pub scroll: ScrollHandle,
    /// The row's width; `None` for a column.
    pub row_width: Option<Pixels>,
}

impl UnitStrip {
    pub fn element(self, cx: &App) -> Div {
        let count = self.cards.len();
        let strip = div()
            .id("units")
            .role(Role::Group)
            .aria_label(LABEL)
            .flex()
            .gap(px(GAP));
        let Some(width) = self.row_width else {
            let column = strip.flex_col().children(self.cards);
            // As high as the contents beside it, so that many units make the page no longer.
            return rest_of_page(scrollable(column, &self.scroll))
                .flex_none()
                .w(COLUMN_WIDTH);
        };
        let paper = colors(cx).background;
        let cut = cut_off(count, -f32::from(self.scroll.offset().x), f32::from(width));
        let before = (cut.before > 0).then(|| fade(FADE_BEFORE, 270.0, paper).left_0());
        let after = (cut.after > 0).then(|| fade(FADE_AFTER, 90.0, paper).right_0());
        let row = scrollable_row(strip.children(self.cards), &self.scroll);
        let more = (cut.after > 0).then(|| {
            let (focus, scroll) = (self.focus, self.scroll);
            let next = count - cut.after;
            more_button(cut.after, cx).on_click(move |_, window, cx| {
                let x = px(end(next)) - width;
                let place = scroll.offset();
                scroll.set_offset(point(-x, place.y));
                // The button goes away with the last card, so the focus moves to the card.
                if let Some(card) = focus.get(next) {
                    window.focus(card, cx);
                }
                window.refresh();
            })
        });
        div()
            .relative()
            .flex_none()
            .w_full()
            .child(row.w_full())
            .children(before)
            .children(after)
            .children(more.map(|button| {
                div()
                    .absolute()
                    .right(px(4.0))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(button)
            }))
    }
}

/// Hides what is under it towards one end, along `angle`.
fn fade(width: Pixels, angle: f32, paper: Hsla) -> Div {
    let gradient = linear_gradient(
        angle,
        linear_color_stop(paper.opacity(0.0), 0.0),
        linear_color_stop(paper, 1.0),
    );
    div().absolute().top_0().bottom_0().w(width).bg(gradient)
}

fn more_button(count: usize, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let noun = if count == 1 { "unit" } else { "units" };
    pressable("more", format!("Show {count} more storage {noun}"), cx)
        .occlude()
        .flex()
        .h(BUTTON_HEIGHT)
        .items_center()
        .gap(px(4.0))
        .rounded_full()
        .border_1()
        .border_color(colors.border)
        .bg(colors.card)
        .px(px(10.0))
        .type_xs()
        .font_weight(FontWeight::MEDIUM)
        .hover(|style| style.bg(colors.muted))
        .child(text(format!("+{count} more")))
        .child(icon(icons::RIGHT, ICON_SIZE, colors.foreground))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(count: usize, scrolled: f32, width: f32) -> (usize, usize) {
        let CutOff { before, after } = cut_off(count, scrolled, width);
        (before, after)
    }

    #[test]
    fn counts_the_cards_that_are_not_whole() {
        // Three cards end at 256, 520 and 784.
        assert_eq!(cut(3, 0.0, 784.0), (0, 0));
        assert_eq!(
            cut(3, 0.0, 782.0),
            (0, 0),
            "a little outside is still in view"
        );
        assert_eq!(cut(3, 0.0, 781.0), (0, 1));
        assert_eq!(cut(3, 0.0, 358.0), (0, 2));
        assert_eq!(cut(3, 162.0, 358.0), (1, 1));
        assert_eq!(cut(3, 426.0, 358.0), (2, 0));
        assert_eq!(cut(0, 0.0, 358.0), (0, 0));
    }
}
