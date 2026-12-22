use super::config::{
    ASCENDING, COLUMN_GAP, DESCENDING, EDGE_PADDING, GUTTER, HEADER_HEIGHT, HEADER_LINE,
    HEADER_SIZE, SELECT_ALL, SORT_ICON_SIZE, SORT_MENU_WIDTH, TALL_HEADER_HEIGHT,
    WIDE_SELECTION_WIDTH,
};
use super::types::{Align, Column, Sort};
use super::view::{DataTable, Layout};
use crate::assets::icons;
use crate::components::button::focus_ring;
use crate::components::checkbox::checkbox;
use crate::components::icon::icon;
use crate::components::select::{Select, SelectOption};
use crate::components::text::text;
use crate::theme::{Colors, colors};
use gpui::{Context, Div, Role, SharedString, Stateful, div, prelude::*, px};
use oi_core::items::item_sort_config::SortDirection;

impl Sort {
    /// What a press on the heading of `column` sorts by: the largest first, then the other way.
    fn after_press(current: Option<Self>, column: &'static str) -> Self {
        let was_descending = current
            .is_some_and(|sort| sort.column == column && sort.direction == SortDirection::Desc);
        let direction = if was_descending {
            SortDirection::Asc
        } else {
            SortDirection::Desc
        };
        Self { column, direction }
    }
}

impl<R: 'static> DataTable<R> {
    pub(super) fn header(
        &self,
        layout: &Layout<R>,
        sort: Option<Sort>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = colors(cx);
        let tick_box = self.selection.as_ref().map(|_| {
            let toggle = cx.listener(|this, tick: &bool, _, cx| this.toggle_all(*tick, cx));
            div()
                .id("tick-all-cell")
                .role(Role::ColumnHeader)
                .flex()
                .flex_none()
                .w(px(layout.selection_width))
                .child(
                    checkbox("tick-all", self.all_ticked(), SELECT_ALL, toggle, cx)
                        .debug_selector(|| format!("text:{SELECT_ALL}")),
                )
        });
        let columns = layout.columns.iter().zip(&layout.widths);
        let headings: Vec<_> = columns
            .enumerate()
            .map(|(index, (column, width))| {
                let menu = (index == 0)
                    .then(|| self.sort_menu(layout, sort, cx))
                    .flatten();
                let heading = match menu {
                    Some(menu) => Some(menu.into_any_element()),
                    None => {
                        let sort = sort.filter(|sort| sort.column == column.id);
                        let heading = self.heading(column, sort, colors, cx);
                        heading.map(IntoElement::into_any_element)
                    }
                };
                div()
                    .id(column.id)
                    .role(Role::ColumnHeader)
                    .aria_label(column.header)
                    .flex_none()
                    .w(px(*width))
                    .children(heading)
            })
            .collect();
        let is_tall = tick_box.is_some() && layout.selection_width >= WIDE_SELECTION_WIDTH;
        let height = if is_tall {
            TALL_HEADER_HEIGHT
        } else {
            HEADER_HEIGHT
        };
        div()
            .id("header")
            .role(Role::Row)
            .aria_row_index(1)
            .flex()
            .flex_none()
            .items_center()
            // The line under it comes on top, as the tick box alone is as high as the header.
            .min_h(height + HEADER_LINE)
            .gap(px(COLUMN_GAP))
            .pl(px(EDGE_PADDING))
            // The scrollbar is beside the rows and not beside the header.
            .pr(px(EDGE_PADDING + GUTTER))
            .border_b_1()
            .border_color(colors.border_strong)
            .text_size(HEADER_SIZE)
            .text_color(colors.muted_foreground)
            .children(tick_box)
            .children(headings)
    }

    /// What sorts a compact table, in the place of its first heading.
    fn sort_menu(
        &self,
        layout: &Layout<R>,
        sort: Option<Sort>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let menu = self.options.columns.compact.as_ref();
        let menu = menu.filter(|_| layout.compact)?;
        let options = menu.sort_options.iter().map(|option| SelectOption {
            trigger_label: Some(option.trigger_label.into()),
            ..SelectOption::new(Some(option.sort), option.label)
        });
        let options: Vec<_> = options.collect();
        let choose = cx.listener(|this, sort: &Option<Sort>, _, cx| {
            if let Some(sort) = *sort {
                this.sort_by(sort, cx);
            }
        });
        let select = Select::new("sort", menu.sort_label, options, sort, choose);
        Some(div().w_full().max_w(SORT_MENU_WIDTH).child(select))
    }

    fn heading(
        &self,
        column: &Column<R>,
        sort: Option<Sort>,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        if column.hide_header {
            return None;
        }
        let heading = div()
            .id("sort")
            .flex()
            .h(HEADER_HEIGHT)
            .items_center()
            .gap(px(4.0))
            .when(column.align == Align::Right, |heading| {
                heading.justify_end()
            })
            .child(text(column.header));
        if column.sort_value.is_none() {
            return Some(heading);
        }
        let arrow = sort.map(|sort| match sort.direction {
            SortDirection::Asc => (icons::ARROW_UP, ASCENDING),
            SortDirection::Desc => (icons::ARROW_DOWN, DESCENDING),
        });
        // GPUI has nothing like `aria-sort`, so the name says it.
        let label = arrow.map_or_else(
            || SharedString::from(column.header),
            |(_, order)| format!("{}, {order}", column.header).into(),
        );
        let id = column.id;
        let heading = heading
            .role(Role::Button)
            .aria_label(label)
            .tab_index(0)
            .cursor_pointer()
            .hover(|style| style.text_color(colors.foreground))
            .children(arrow.map(|(arrow, _)| icon(arrow, SORT_ICON_SIZE, colors.muted_foreground)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.sort_by(Sort::after_press(sort, id), cx);
            }));
        Some(focus_ring(heading, colors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_sorts_the_largest_first_and_then_turns_around() {
        let sort = |column, direction| Sort { column, direction };
        let falling = sort("price", SortDirection::Desc);
        let rising = sort("price", SortDirection::Asc);
        assert_eq!(Sort::after_press(None, "price"), falling);
        assert_eq!(Sort::after_press(Some(falling), "price"), rising);
        assert_eq!(Sort::after_press(Some(rising), "price"), falling);
        let float = sort("float", SortDirection::Desc);
        assert_eq!(Sort::after_press(Some(falling), "float"), float);
    }
}
