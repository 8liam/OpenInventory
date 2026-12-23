use super::card::inspect_card;
use super::config::{BORDER, CLOSE, HEIGHT_SHARE, PADDING, WIDTH, WIDTH_SHARE};
use crate::components::button::ghost_button;
use crate::components::dialog::{DialogOptions, close_dialog, open_dialog};
use crate::components::text::{paragraph, text};
use crate::platform::host;
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, px,
    relative,
};
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;

struct InspectDialog {
    item: Arc<ListedItem>,
    currency: SharedString,
    /// Read once, so that the line about the trade lock does not change under the user.
    now: i64,
}

fn options(item: &ListedItem) -> DialogOptions {
    DialogOptions {
        backdrop_closes: true,
        max_width_share: WIDTH_SHARE,
        ..DialogOptions::new(item.name.clone(), WIDTH)
    }
}

/// Shows `item`, with its prices in `currency`.
pub fn open_inspect(
    item: Arc<ListedItem>,
    currency: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let options = options(&item);
    let now = host(cx).now_ms();
    open_dialog(options, window, cx, |_, _| InspectDialog {
        item,
        currency,
        now,
    });
}

impl Render for InspectDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let width = options(&self.item).width_in(viewport.width) - BORDER * 2.0 - PADDING * 2.0;
        let title = paragraph(self.item.name.clone(), None)
            .min_w(px(0.0))
            .line_height(relative(1.375))
            .font_weight(FontWeight::SEMIBOLD);
        let close = ghost_button("close", CLOSE, cx)
            .h(px(28.0))
            .px(px(8.0))
            .type_xs()
            .child(text(CLOSE))
            .on_click(|_, window, cx| close_dialog(window, cx));
        let header = div()
            .flex()
            .flex_none()
            .items_start()
            .justify_between()
            .gap(px(8.0))
            .border_b_1()
            .border_color(colors(cx).border)
            .px(PADDING)
            .py(px(12.0))
            .child(title)
            .child(close);
        let card = inspect_card(&self.item, &self.currency, self.now, width, cx);
        div()
            .flex()
            .flex_col()
            .max_h(viewport.height * HEIGHT_SHARE - BORDER * 2.0)
            .child(header)
            .child(
                div()
                    .id("inspected")
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .child(card),
            )
    }
}
