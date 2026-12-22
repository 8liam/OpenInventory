use super::config::{
    CHECKED_BAR, CHECKED_HOVER_SHARE, CHECKED_SHARE, COLUMN_GAP, EDGE_PADDING, SELECT_ROW,
};
use super::types::{Align, Column};
use super::view::{DataTable, Layout};
use crate::components::checkbox::{Checked, checkbox};
use crate::theme::{TypeScale, colors, tabular_features};
use gpui::{
    AnyElement, App, Context, Div, Pixels, Role, SharedString, Stateful, Window, div, prelude::*,
    px,
};
use std::sync::Arc;

const FOCUS_WIDTH: Pixels = px(2.0);

impl<R: 'static> DataTable<R> {
    pub(super) fn row(
        &self,
        index: usize,
        row: &Arc<R>,
        layout: &Layout<R>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = colors(cx);
        let key = (self.options.row_key)(row);
        let ticked = self
            .selection
            .as_ref()
            .map(|selection| selection.read(cx).contains(key));
        let is_ticked = ticked == Some(true);
        let has_keyboard = index == self.active
            && self.focus.is_focused(window)
            && window.last_input_was_keyboard();
        let tick_box = ticked.map(|ticked| self.tick_box(index, ticked, layout, cx));
        let columns = layout.columns.iter().zip(&layout.widths);
        let cells: Vec<_> = columns
            .map(|(column, width)| cell(column, row, px(*width), window, cx))
            .collect();
        div()
            // By key and not by place, so that what is open or hovered stays with its row.
            .id(SharedString::from(key.to_owned()))
            .role(Role::Row)
            // The header is the first row.
            .aria_row_index(index + 2)
            .when_some(ticked, |row, ticked| row.aria_selected(ticked))
            .when(index == self.active, |row| row.aria_active_descendant())
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(layout.row_height))
            .gap(px(COLUMN_GAP))
            .px(px(EDGE_PADDING))
            .border_b_1()
            .border_color(colors.border)
            .when(ticked.is_some(), |row| {
                let hover = if is_ticked {
                    colors.accent.opacity(CHECKED_HOVER_SHARE)
                } else {
                    colors.muted
                };
                row.cursor_pointer()
                    .hover(|style| style.bg(hover))
                    .on_click(cx.listener(move |this, event, _, cx| this.click(index, event, cx)))
            })
            .when(is_ticked, |row| {
                let bar = div().absolute().left_0().top_0().bottom_0();
                row.bg(colors.accent.opacity(CHECKED_SHARE))
                    .child(bar.w(CHECKED_BAR).bg(colors.accent_ink))
            })
            .children(tick_box)
            .children(cells)
            .when(has_keyboard, |row| {
                let ring = div().absolute().inset_0();
                row.child(ring.border(FOCUS_WIDTH).border_color(colors.accent_ink))
            })
    }

    fn tick_box(
        &self,
        index: usize,
        ticked: bool,
        layout: &Layout<R>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let table = cx.weak_entity();
        let state = Checked::from(ticked);
        let toggle = move |_: &bool, window: &mut Window, cx: &mut App| {
            let extend = window.modifiers().shift;
            let press = |table: &mut Self, cx: &mut Context<Self>| table.press(index, extend, cx);
            // The table is gone when this fails, and its rows with it.
            let _ = table.update(cx, press);
        };
        // The keyboard ticks the row itself, so Tab skips the box.
        let tick_box = checkbox("tick", state, SELECT_ROW, toggle, cx).tab_stop(false);
        div()
            .id("tick-cell")
            .role(Role::GridCell)
            .flex()
            .flex_none()
            .h_full()
            .w(px(layout.selection_width))
            .items_center()
            // Beside the box is still the box's cell: a near miss ticks nothing by accident.
            .cursor_pointer()
            .child(tick_box)
    }
}

fn cell<R>(
    column: &Column<R>,
    row: &Arc<R>,
    width: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let content = (column.cell)(row, width, window, cx);
    div()
        .id(column.id)
        .role(Role::GridCell)
        .flex_none()
        .w(width)
        // No ellipsis: everything in the cell would inherit it, also text of several lines.
        .overflow_hidden()
        .whitespace_nowrap()
        .when(column.align == Align::Right, |cell| {
            cell.text_right()
                .mono()
                .type_xs()
                .font_features(tabular_features())
        })
        .child(content)
        .into_any_element()
}
