use super::config::{GAP, HEADER_HEIGHT, SELECT_ALL, SELECT_ALL_TEXT};
use super::view::ItemGrid;
use crate::components::checkbox::{Checked, checkbox};
use crate::components::data_table::config::SORT_MENU_WIDTH;
use crate::components::select::{Select, SelectOption};
use crate::components::text::text;
use crate::theme::{TypeScale, colors};
use gpui::{Context, Div, div, prelude::*, px};
use oi_core::items::item_sort_config::{ITEM_SORT_LABEL, ITEM_SORTS, ItemSortId};

impl ItemGrid {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> Div {
        let colors = colors(cx);
        let select_all = self.selection.as_ref().map(|_| {
            let state = Checked::of(self.ticked, self.order.rows().len());
            let toggle = cx.listener(|this, tick: &bool, _, cx| this.toggle_all(*tick, cx));
            let tick = state != Checked::Yes;
            div()
                .id("select-all")
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(checkbox("tick-all", state, SELECT_ALL, toggle, cx))
                .child(text(SELECT_ALL_TEXT))
                // The words are the box's label, so a press on them is one on it.
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_all(tick, cx)))
        });
        let options = ITEM_SORTS.iter().map(|sort| SelectOption {
            trigger_label: Some(sort.trigger_label.into()),
            ..SelectOption::new(sort.id, sort.label)
        });
        let choose = cx.listener(|this, sort: &ItemSortId, _, cx| {
            this.sort = *sort;
            cx.notify();
        });
        let options: Vec<_> = options.collect();
        let menu = Select::new("sort", ITEM_SORT_LABEL, options, self.sort, choose);
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(GAP))
            .h(HEADER_HEIGHT)
            .border_b_1()
            .border_color(colors.border)
            .px(px(16.0))
            .type_xs()
            .text_color(colors.muted_foreground)
            .child(div().children(select_all))
            .child(div().w(SORT_MENU_WIDTH).child(menu))
    }
}
