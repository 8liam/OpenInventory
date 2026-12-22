use super::columns::{card_width, columns_for};
use super::config::{
    CARD_HEIGHT_WITH_LOCATION, CARD_HEIGHT_WITHOUT_LOCATION, COUNT, EMPTY, GAP, MIN_HEIGHT,
    PADDING, keys as sideways,
};
use super::rows::Rows;
use crate::components::bring_into_view::{BringIntoView, bring_focus_into_view, offer};
use crate::components::button::ring_shadow;
use crate::components::data_table::config::keys;
use crate::components::data_table::{Order, Sort, SortValue};
use crate::components::item_action::ItemContext;
use crate::components::item_grid_card::{Card, item_grid_card};
use crate::components::item_sort::{item_sort, item_sort_value};
use crate::components::long_list::{
    empty_list, keyboard_place, list_body, list_footer, list_frame, place_of, whole_rows,
};
use crate::components::scrollbar::{Grip, ScrollArea, WIDTH as SCROLLBAR_WIDTH, scrollbar};
use crate::components::selection::Selection;
use crate::theme::colors;
use gpui::{
    AnyElement, App, Bounds, Context, Div, Entity, FocusHandle, IntoElement, KeyDownEvent,
    ListOffset, Pixels, Render, Role, Stateful, Subscription, Window, container_query, div, list,
    prelude::*, px,
};
use oi_core::items::item_sort_config::ItemSortId;
use oi_core::items::listed_item::ListedItem;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

type ValueOf = Box<dyn for<'a> Fn(&'a ListedItem) -> SortValue<'a>>;

/// The item table's card view: the same frame and footer, a header with the sort menu, and rows of
/// cards. A row is as high as its tallest card.
pub struct ItemGrid {
    context: ItemContext,
    pub(super) order: Order<ListedItem>,
    pub(super) sort: ItemSortId,
    pub(super) selection: Option<Entity<Selection>>,
    /// How many cards are ticked. Counted when that changes, not in every frame.
    pub(super) ticked: usize,
    active: usize,
    focus: FocusHandle,
    rows: Rows,
    /// How many cards were in a row in the last frame.
    columns: usize,
    /// The keyboard went to another card, which has to come into view.
    has_moved: bool,
    grip: Grip,
    /// Where the whole grid was in the last frame.
    place: Rc<Cell<Bounds<Pixels>>>,
    _watch: Option<Subscription>,
}

impl ItemGrid {
    pub fn new(
        context: ItemContext,
        sort: ItemSortId,
        selection: Option<Entity<Selection>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let watch = selection.as_ref().map(|selection| {
            cx.observe(selection, |this, _, cx| {
                this.count_ticked(cx);
                cx.notify();
            })
        });
        Self {
            context,
            order: Order::default(),
            sort,
            selection,
            ticked: 0,
            active: 0,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            rows: Rows::default(),
            columns: 1,
            has_moved: false,
            grip: Grip::default(),
            place: Rc::default(),
            _watch: watch,
        }
    }

    /// Other items, or the same ones after a refresh. The scroll position stays; for a new filter
    /// call [`Self::scroll_to_top`] too.
    pub fn set_items(&mut self, items: Vec<Arc<ListedItem>>, cx: &mut Context<Self>) {
        self.order.set_rows(items);
        self.count_ticked(cx);
        cx.notify();
    }

    /// For cards that show something else than before, like prices in another currency.
    pub fn set_context(&mut self, context: ItemContext, cx: &mut Context<Self>) {
        self.context = context;
        self.order.forget();
        cx.notify();
    }

    pub fn scroll_to_top(&mut self, cx: &mut Context<Self>) {
        self.active = 0;
        self.rows.list.scroll_to(ListOffset::default());
        cx.notify();
    }

    fn count_ticked(&mut self, cx: &App) {
        let selection = self.selection.as_ref().map(|selection| selection.read(cx));
        let keys = self.order.rows().iter().map(|item| item.row_key());
        self.ticked = selection.map_or(0, |selection| selection.count(keys));
    }

    pub(super) fn toggle_all(&self, tick: bool, cx: &mut Context<Self>) {
        if let Some(selection) = &self.selection {
            let items = self.order.rows().iter().filter(|_| tick);
            let keys = items.map(|item| item.row_key());
            selection.update(cx, |selection, cx| selection.set(keys, cx));
        }
    }

    fn press(&mut self, index: usize, extend: bool, cx: &mut Context<Self>) {
        self.active = index;
        if let Some(selection) = &self.selection {
            let keys = self.order.ordered().iter().map(|item| item.row_key());
            selection.update(cx, |selection, cx| selection.press(index, keys, extend, cx));
        }
        cx.notify();
    }

    fn card_height(&self) -> Pixels {
        px(if self.context.show_location {
            CARD_HEIGHT_WITH_LOCATION
        } else {
            CARD_HEIGHT_WITHOUT_LOCATION
        })
    }

    fn cards_per_page(&self) -> usize {
        let viewport = self.rows.list.viewport_bounds().size.height;
        whole_rows(viewport, self.card_height() + px(GAP)) * self.columns
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Keys pressed on something inside a card are for that.
        if !self.focus.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let last = self.order.ordered().len().saturating_sub(1);
        let back = |by: usize| self.active.saturating_sub(by);
        let next = match event.keystroke.key.as_str() {
            sideways::RIGHT => self.active + 1,
            sideways::LEFT => back(1),
            keys::NEXT => self.active + self.columns,
            keys::PREVIOUS => back(self.columns),
            keys::PAGE_DOWN => self.active + self.cards_per_page(),
            keys::PAGE_UP => back(self.cards_per_page()),
            keys::FIRST => 0,
            keys::LAST => last,
            key if keys::ACTIVATE.contains(&key) && self.selection.is_some() => {
                cx.stop_propagation();
                self.press(self.active, false, cx);
                return;
            }
            _ => return,
        };
        cx.stop_propagation();
        self.active = next.min(last);
        self.rows.reveal(self.active / self.columns);
        self.has_moved = true;
        cx.notify();
    }

    /// Where the row of the card the keyboard is on shows in the window.
    fn active_place(&self) -> Bounds<Pixels> {
        let row = self.active / self.columns;
        let is_last = row + 1 >= self.order.ordered().len().div_ceil(self.columns);
        keyboard_place(
            self.rows.list.bounds_for_item(row),
            self.card_height(),
            self.rows.list.viewport_bounds(),
            is_last.then(|| self.place.get().bottom()),
        )
    }

    /// Puts the items in order and tells the list about its rows, as far as either has changed.
    fn prepare(&mut self, width: f32) {
        let sort = item_sort(self.sort);
        let threshold = self.context.threshold;
        // Without the type of its result, a closure's would not follow the item it is given.
        let value: Option<ValueOf> = sort.map(|sort| -> ValueOf {
            let field = sort.field;
            Box::new(move |item| item_sort_value(item, field, threshold))
        });
        let sort = sort.map(|sort| Sort {
            column: sort.field.as_str(),
            direction: sort.direction,
        });
        let is_reordered = self.order.put_in(sort, value.as_deref());
        let count = self.order.ordered().len();
        self.active = self.active.min(count.saturating_sub(1));

        let estimate = self.card_height() + px(GAP);
        let columns = columns_for(width);
        let rows = count.div_ceil(columns);
        if columns != self.columns || rows != self.rows.list.item_count() {
            let mut top = self.rows.list.logical_scroll_top();
            if columns != self.columns {
                // The card that was first in view stays in the first row.
                top = ListOffset {
                    item_ix: top.item_ix * self.columns / columns,
                    offset_in_item: px(0.0),
                };
            }
            self.rows.reset(rows, top, estimate);
            self.columns = columns;
        } else if is_reordered {
            self.rows.list.remeasure();
        }
        self.rows.estimate(estimate);
    }

    fn row(
        &self,
        row: usize,
        card_width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let items = self.order.ordered().iter().enumerate();
        let items = items.skip(row * self.columns).take(self.columns);
        let cards: Vec<_> = items
            .map(|(index, item)| self.card(index, item, card_width, window, cx))
            .collect();
        // Half the gap on either side, and the padding of the list at its two ends.
        // Not from `self.rows`, whose list is borrowed while it asks for a row.
        let is_last = (row + 1) * self.columns >= self.order.ordered().len();
        let edge = |is_edge: bool| px(if is_edge { PADDING } else { GAP / 2.0 });
        div()
            .id(("row", row))
            .role(Role::Row)
            .aria_row_index(row + 1)
            .flex()
            .gap(px(GAP))
            .px(px(PADDING))
            .pt(edge(row == 0))
            .pb(edge(is_last))
            .children(cards)
            .into_any_element()
    }

    fn card(
        &self,
        index: usize,
        item: &Arc<ListedItem>,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let selection = self.selection.as_ref().map(|selection| selection.read(cx));
        let card = Card {
            item,
            context: &self.context,
            width,
            ticked: selection.map(|selection| selection.contains(item.row_key())),
            shows_tick_box: self.ticked > 0,
        };
        let has_keyboard = index == self.active
            && self.focus.is_focused(window)
            && window.last_input_was_keyboard();
        let toggle = cx.listener(move |this, _: &bool, window, cx| {
            this.press(index, window.modifiers().shift, cx);
        });
        let ring = ring_shadow(colors(cx));
        item_grid_card(&card, toggle, window, cx)
            .role(Role::GridCell)
            .when_some(card.ticked, |card, ticked| card.aria_selected(ticked))
            .when(index == self.active, |card| card.aria_active_descendant())
            .when(has_keyboard, |card| card.shadow(ring))
            .when(self.selection.is_some(), |card| {
                card.on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    this.press(index, event.modifiers().shift, cx);
                }))
            })
    }

    fn frame(&mut self, width: Pixels, cx: &mut Context<Self>) -> Div {
        self.prepare(f32::from(width));
        let count = self.order.ordered().len();
        let body = if count == 0 {
            empty_list(EMPTY, cx)
        } else {
            self.body(width, cx)
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.header(cx))
            .child(body)
            .child(list_footer(count, COUNT, cx))
    }

    fn body(&self, width: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let card_width = card_width(f32::from(width), self.columns);
        let draw =
            cx.processor(move |this, row: usize, window, cx| this.row(row, card_width, window, cx));
        // The cards go all the way to the frame, so the scrollbar lies over their edge.
        let area = ScrollArea::List(self.rows.list.clone());
        let bar = scrollbar(area.clone(), self.grip.clone());
        let bar = div().absolute().top_0().bottom_0().right_0().child(bar);
        let body = div()
            .id("body")
            .role(Role::RowGroup)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_action(cx.listener(|this, _: &BringIntoView, _, cx| {
                offer(this.active_place(), cx);
            }))
            .relative()
            .flex_1()
            .min_h(px(0.0))
            .child(list(self.rows.list.clone(), draw).size_full())
            .child(self.rows.watch_width(cx))
            .child(bar.w(px(SCROLLBAR_WIDTH)));
        list_body(body, area).into_any_element()
    }
}

impl Render for ItemGrid {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Not from the key itself: where a row is that was never drawn is known after this frame.
        if std::mem::take(&mut self.has_moved) {
            bring_focus_into_view(window, cx);
        }
        // How many cards fit depends on the grid's own width, which is known once its place is.
        let grid = cx.entity();
        let content = container_query(move |size, _, cx| {
            grid.update(cx, |grid, cx| grid.frame(size.width, cx))
        });
        let rows = self.order.rows().len().div_ceil(self.columns);
        list_frame(MIN_HEIGHT, cx)
            .id(("grid", cx.entity_id()))
            .role(Role::Grid)
            .aria_row_count(rows)
            .aria_column_count(self.columns)
            .child(content.flex_1().min_h(px(0.0)))
            .child(place_of(&self.place))
    }
}
