use super::config::{
    BOX_SIDE, DISABLED_BOX_OPACITY, DISABLED_OPACITY, FLOAT_WIDTH, GAP, INSPECT_WIDTH,
    LOCATION_WIDTH, NARROW_GAP, PRICE_WIDTH, ROW_PADDING,
};
use crate::components::checkbox::{Checked, checkbox};
use crate::components::data_table::config::{CHECKED_BAR, CHECKED_HOVER_SHARE, CHECKED_SHARE};
use crate::components::inspect_button::inspect_button;
use crate::components::item_action::ItemContext;
use crate::components::item_cell::fitted_item_cell;
use crate::components::item_label::NameFit;
use crate::components::text::{paragraph, text, truncated};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{App, Div, Pixels, Role, SharedString, Stateful, Window, div, prelude::*, px};
use oi_core::copy::common::EMPTY;
use oi_core::copy::item_columns::FLOAT;
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::{format_float, format_money};
use std::rc::Rc;
use std::sync::Arc;

const FOCUS_WIDTH: Pixels = px(2.0);

/// A skin that can go into the trade-up, with everything needed to choose it.
pub struct CandidateRow<'a> {
    pub item: &'a Arc<ListedItem>,
    pub context: &'a ItemContext,
    pub width: f32,
    pub is_picked: bool,
    /// The trade-up is full, or takes the other kind.
    pub is_disabled: bool,
    pub has_keyboard: bool,
}

impl CandidateRow<'_> {
    fn price(&self) -> String {
        let currency = &self.context.currency;
        self.item
            .price
            .map_or_else(|| EMPTY.to_owned(), |price| format_money(price, currency))
    }

    fn float(&self) -> String {
        self.item
            .wear
            .map_or_else(|| EMPTY.to_owned(), format_float)
    }

    /// What the row says, for screen readers.
    fn label(&self) -> String {
        let float = format!("{FLOAT}: {}", self.float());
        let location = self.item.location_name.clone();
        [self.item.name.clone(), float, location, self.price()].join(" ")
    }

    pub fn element(
        &self,
        toggle: impl Fn(&mut Window, &mut App) + 'static,
        window: &Window,
        cx: &App,
    ) -> Stateful<Div> {
        let colors = colors(cx);
        let is_large = Viewport::of(window).is_large_up();
        let gap = if is_large { GAP } else { NARROW_GAP };
        let hover = if self.is_picked {
            colors.accent.opacity(CHECKED_HOVER_SHARE)
        } else {
            colors.muted
        };
        let label = div()
            .id("label")
            .flex()
            .flex_1()
            .min_w(px(0.0))
            .items_center()
            .gap(px(gap))
            .py(px(6.0));
        let toggle = Rc::new(toggle);
        let by_box = Rc::clone(&toggle);
        let is_disabled = self.is_disabled;
        let tick = move |_: &bool, window: &mut Window, cx: &mut App| {
            if !is_disabled {
                by_box(window, cx);
            }
        };
        // The arrows go through the rows, so Tab passes the boxes.
        let tick_box = checkbox(
            "pick",
            Checked::from(self.is_picked),
            self.label(),
            tick,
            cx,
        )
        .tab_stop(false)
        .size(px(BOX_SIDE))
        .when(is_disabled, |tick_box| {
            tick_box.opacity(DISABLED_BOX_OPACITY).cursor_not_allowed()
        });
        let label = label.child(tick_box);
        let taken = 2.0 * ROW_PADDING + INSPECT_WIDTH + gap;
        let room = self.width - taken;
        let label = if is_large {
            label.children(self.columns(room, window, cx))
        } else {
            label.children(self.stacked(room, window, cx))
        };
        let label = if is_disabled {
            label.opacity(DISABLED_OPACITY).cursor_not_allowed()
        } else {
            let press = move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                toggle(window, cx);
            };
            label.cursor_pointer().on_click(press)
        };
        let inspect = div().flex().flex_none().w(px(INSPECT_WIDTH));
        div()
            // By key and not by place, so that what is hovered stays with its row.
            .id(SharedString::from(self.item.row_key().to_owned()))
            .role(Role::ListItem)
            .relative()
            .flex()
            .w(px(self.width))
            .items_center()
            .gap(px(gap))
            .border_b_1()
            .border_color(colors.border)
            .px(px(ROW_PADDING))
            .hover(|style| style.bg(hover))
            .when(self.is_picked, |row| {
                let bar = div().absolute().left_0().top_0().bottom_0();
                row.bg(colors.accent.opacity(CHECKED_SHARE))
                    .child(bar.w(CHECKED_BAR).bg(colors.accent_ink))
            })
            .child(label)
            .child(inspect.children(inspect_button(self.item, self.context, cx)))
            .when(self.has_keyboard, |row| {
                let ring = div().absolute().inset_0();
                row.child(ring.border(FOCUS_WIDTH).border_color(colors.accent_ink))
            })
    }

    fn cell(&self, room: f32, window: &Window, cx: &App) -> Div {
        let fit = NameFit::responsive(window);
        div()
            .min_w(px(0.0))
            .child(fitted_item_cell(self.item, self.context, fit, px(room), cx))
    }

    fn columns(&self, room: f32, window: &Window, cx: &App) -> [Div; 4] {
        let figures = FLOAT_WIDTH + LOCATION_WIDTH + PRICE_WIDTH;
        let room = room - BOX_SIDE - figures - 4.0 * GAP;
        let muted = colors(cx).muted_foreground;
        let right = |words: Div, width| words.flex_none().w(px(width)).text_right();
        let quiet = |words: Div, width| right(words, width).type_xs().text_color(muted);
        [
            self.cell(room, window, cx).flex_1(),
            quiet(text(self.float()).tabular(), FLOAT_WIDTH),
            quiet(truncated(self.item.location_name.clone()), LOCATION_WIDTH),
            right(text(self.price()).tabular(), PRICE_WIDTH),
        ]
    }

    /// The float and the place under the item, and the price beside both.
    fn stacked(&self, room: f32, window: &Window, cx: &App) -> [Div; 2] {
        // The price takes what it needs, which is hardly ever more than its column would be.
        let room = room - BOX_SIDE - PRICE_WIDTH - 2.0 * NARROW_GAP;
        let detail = div()
            .flex()
            .flex_wrap()
            .min_w(px(0.0))
            .gap_x(px(8.0))
            .mt(px(4.0))
            .type_xs()
            .text_color(colors(cx).muted_foreground)
            .child(
                text(format!("{FLOAT}: {}", self.float()))
                    .flex_none()
                    .tabular(),
            )
            .child(paragraph(self.item.location_name.clone(), None).min_w(px(0.0)));
        [
            div()
                .flex_1()
                .min_w(px(0.0))
                .child(self.cell(room, window, cx))
                .child(detail),
            text(self.price()).flex_none().tabular(),
        ]
    }
}
