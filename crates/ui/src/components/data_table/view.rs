use super::config::{EMPTY, GUTTER, MIN_HEIGHT, ROWS, keys, selection_width};
use super::fit::{fit_layout, track_widths};
use super::order::Order;
use super::types::{Column, Columns, Sort};
use crate::components::bring_into_view::{BringIntoView, bring_focus_into_view, offer};
use crate::components::checkbox::Checked;
use crate::components::long_list::{
    empty_list, keyboard_place, list_body, list_footer, list_frame, place_of, whole_rows,
};
use crate::components::scrollbar::{Grip, ScrollArea, scrollbar};
use crate::components::selection::Selection;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Div, Entity, FocusHandle, IntoElement,
    KeyDownEvent, Pixels, Render, Role, Subscription, UniformListScrollHandle, Window,
    container_query, div, point, prelude::*, px, size, uniform_list,
};
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

pub struct TableOptions<R> {
    pub columns: Columns<R>,
    pub row_key: fn(&R) -> &str,
    pub row_height: f32,
    pub initial_sort: Option<Sort>,
}

/// The table. It keeps the sort, the scroll position and the row the keyboard is on. The rows come
/// from the caller, who may filter them, and what is ticked is in a [`Selection`] both can read.
pub struct DataTable<R: 'static> {
    pub(super) options: TableOptions<R>,
    order: Order<R>,
    sort: Option<Sort>,
    pub(super) selection: Option<Entity<Selection>>,
    /// How many rows are ticked. Counted when that changes, not in every frame.
    ticked: usize,
    pub(super) active: usize,
    pub(super) focus: FocusHandle,
    scroll: UniformListScrollHandle,
    /// The height of a row in the last frame's layout.
    drawn_height: Pixels,
    /// Where the whole table was then.
    place: Rc<Cell<Bounds<Pixels>>>,
    grip: Grip,
    watch: Option<Subscription>,
}

/// The columns that fit, for one frame.
pub(super) struct Layout<R> {
    pub columns: Vec<Column<R>>,
    /// In pixels, one per column.
    pub widths: Vec<f32>,
    pub compact: bool,
    pub row_height: f32,
    pub selection_width: f32,
}

impl<R: 'static> DataTable<R> {
    pub fn new(options: TableOptions<R>, cx: &mut Context<Self>) -> Self {
        Self {
            sort: options.initial_sort,
            options,
            order: Order::default(),
            selection: None,
            ticked: 0,
            active: 0,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            scroll: UniformListScrollHandle::new(),
            drawn_height: px(0.0),
            place: Rc::default(),
            grip: Grip::default(),
            watch: None,
        }
    }

    /// Gives every row a tick box.
    pub fn selectable(mut self, selection: Entity<Selection>, cx: &mut Context<Self>) -> Self {
        self.watch = Some(cx.observe(&selection, |this, _, cx| {
            this.count_ticked(cx);
            cx.notify();
        }));
        self.selection = Some(selection);
        self.count_ticked(cx);
        self
    }

    /// Other rows, or the same ones after a refresh. The scroll position stays; for a new filter
    /// call [`Self::scroll_to_top`] too.
    pub fn set_rows(&mut self, rows: Vec<Arc<R>>, cx: &mut Context<Self>) {
        self.order.set_rows(rows);
        self.count_ticked(cx);
        cx.notify();
    }

    /// For columns that show something else than before, like prices in another currency.
    pub fn set_columns(&mut self, columns: Columns<R>, cx: &mut Context<Self>) {
        self.options.columns = columns;
        self.order.forget();
        cx.notify();
    }

    pub fn scroll_to_top(&mut self, cx: &mut Context<Self>) {
        self.active = 0;
        self.area().scroll_to(px(0.0));
        cx.notify();
    }

    pub(super) fn sort_by(&mut self, sort: Sort, cx: &mut Context<Self>) {
        self.sort = Some(sort);
        cx.notify();
    }

    /// The sort in use. One that this layout has no heading or menu entry for, because its column
    /// is hidden, gives way to the first one until it can be shown again.
    pub(super) fn active_sort(&self, layout: &Layout<R>) -> Option<Sort> {
        let menu = self.options.columns.compact.as_ref();
        let menu = menu.filter(|_| layout.compact);
        let shown = |sort: &Sort| {
            let mut headings = layout.columns.iter().skip(usize::from(menu.is_some()));
            let mut entries = menu.iter().flat_map(|menu| &menu.sort_options);
            headings.any(|column| column.id == sort.column && column.sort_value.is_some())
                || entries.any(|entry| entry.sort == *sort)
        };
        self.sort.filter(shown).or(self.options.initial_sort)
    }

    pub(super) fn all_ticked(&self) -> Checked {
        Checked::of(self.ticked, self.order.rows().len())
    }

    fn count_ticked(&mut self, cx: &App) {
        let selection = self.selection.as_ref().map(|selection| selection.read(cx));
        let keys = self
            .order
            .rows()
            .iter()
            .map(|row| (self.options.row_key)(row));
        self.ticked = selection.map_or(0, |selection| selection.count(keys));
    }

    pub(super) fn toggle_all(&self, tick: bool, cx: &mut Context<Self>) {
        if let Some(selection) = &self.selection {
            let rows = self.order.rows().iter().filter(|_| tick);
            let keys = rows.map(|row| (self.options.row_key)(row));
            selection.update(cx, |selection, cx| selection.set(keys, cx));
        }
    }

    /// Ticks or unticks a row, or with `extend` ticks everything between the last one and this.
    pub(super) fn press(&self, index: usize, extend: bool, cx: &mut Context<Self>) {
        if let Some(selection) = &self.selection {
            let keys = self
                .order
                .ordered()
                .iter()
                .map(|row| (self.options.row_key)(row));
            selection.update(cx, |selection, cx| selection.press(index, keys, extend, cx));
        }
    }

    pub(super) fn click(&mut self, index: usize, event: &ClickEvent, cx: &mut Context<Self>) {
        self.active = index;
        self.press(index, event.modifiers().shift, cx);
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Keys pressed on something inside a row are for that.
        if !self.focus.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let last = self.order.ordered().len().saturating_sub(1);
        let next = match event.keystroke.key.as_str() {
            keys::NEXT => self.active + 1,
            keys::PREVIOUS => self.active.saturating_sub(1),
            keys::PAGE_DOWN => self.active + self.rows_per_page(),
            keys::PAGE_UP => self.active.saturating_sub(self.rows_per_page()),
            keys::FIRST => 0,
            keys::LAST => last,
            key if keys::ACTIVATE.contains(&key) => {
                cx.stop_propagation();
                self.press(self.active, false, cx);
                return;
            }
            _ => return,
        };
        cx.stop_propagation();
        self.active = next.min(last);
        self.reveal_active();
        bring_focus_into_view(window, cx);
        cx.notify();
    }

    fn area(&self) -> ScrollArea {
        ScrollArea::Handle(self.scroll.0.borrow().base_handle.clone())
    }

    /// Scrolls the rows as little as it takes to show the one the keyboard is on.
    fn reveal_active(&self) {
        let area = self.area();
        let (scrolled, _) = area.position();
        let top = self.drawn_height * self.active;
        let lowest = top + self.drawn_height - area.viewport().size.height;
        area.scroll_to(scrolled.max(lowest).min(top));
    }

    /// Where the row the keyboard is on shows in the window.
    fn active_place(&self) -> Bounds<Pixels> {
        let area = self.area();
        let view = area.viewport();
        let (scrolled, _) = area.position();
        let top = view.top() - scrolled + self.drawn_height * self.active;
        let row = Bounds {
            origin: point(view.left(), top),
            size: size(view.size.width, self.drawn_height),
        };
        let is_last = self.active + 1 >= self.order.ordered().len();
        let footer_end = is_last.then(|| self.place.get().bottom());
        keyboard_place(Some(row), self.drawn_height, view, footer_end)
    }

    fn rows_per_page(&self) -> usize {
        let viewport = self.area().viewport().size.height;
        whole_rows(viewport, self.drawn_height)
    }

    fn layout(&self, width: Pixels, window: &Window) -> Layout<R> {
        let columns = &self.options.columns;
        let selection_width = selection_width(window);
        let leading = [selection_width];
        let leading = &leading[..usize::from(self.selection.is_some())];
        let available = f32::from(width) - GUTTER;
        let compact = columns.compact.as_ref();
        let narrow = compact.map(|compact| compact.columns.as_slice());
        let fitted = fit_layout(&columns.full, narrow, available, leading);
        let compact = compact.filter(|_| fitted.compact);
        Layout {
            widths: track_widths(&fitted.columns, available, leading),
            columns: fitted.columns,
            compact: fitted.compact,
            row_height: compact.map_or(self.options.row_height, |compact| compact.row_height),
            selection_width,
        }
    }

    fn rows(&self, layout: Rc<Layout<R>>, cx: &mut Context<Self>) -> AnyElement {
        let draw = cx.processor(move |this, range: Range<usize>, window, cx| {
            let ordered = this.order.ordered().get(range.clone()).unwrap_or_default();
            let rows = range.zip(ordered);
            rows.map(|(index, row)| this.row(index, row, &layout, window, cx))
                .collect::<Vec<_>>()
        });
        let list = uniform_list("rows", self.order.ordered().len(), draw);
        let bar = scrollbar(self.area(), self.grip.clone());
        let body = div()
            .id("body")
            .role(Role::RowGroup)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_action(cx.listener(|this, _: &BringIntoView, _, cx| {
                offer(this.active_place(), cx);
            }))
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .child(list.track_scroll(&self.scroll).flex_1().h_full())
            .child(bar);
        list_body(body, self.area()).into_any_element()
    }

    fn frame(&mut self, width: Pixels, window: &Window, cx: &mut Context<Self>) -> Div {
        let layout = Rc::new(self.layout(width, window));
        self.drawn_height = px(layout.row_height);
        let sort = self.active_sort(&layout);
        let value = sort.and_then(|sort| self.options.columns.sort_value(sort.column));
        self.order.put_in(sort, value.map(|value| &**value));
        let count = self.order.rows().len();
        self.active = self.active.min(count.saturating_sub(1));
        let header = self.header(&layout, sort, cx);
        let body = if count == 0 {
            empty_list(EMPTY, cx)
        } else {
            self.rows(layout, cx)
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
            .child(list_footer(count, ROWS, cx))
    }
}

impl<R: 'static> Render for DataTable<R> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The columns depend on the table's own width, which is known once its place is.
        let table = cx.entity();
        let content = container_query(move |size, window, cx| {
            table.update(cx, |table, cx| table.frame(size.width, window, cx))
        });
        let content = content.flex_1().min_h(px(0.0));
        list_frame(MIN_HEIGHT, cx)
            .id(("table", cx.entity_id()))
            .role(Role::Grid)
            // The header is a row too.
            .aria_row_count(self.order.rows().len() + 1)
            .child(content)
            .child(place_of(&self.place))
    }
}
