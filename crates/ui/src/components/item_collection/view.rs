use super::filter::ItemFilter;
use crate::components::data_table::{DataTable, TableOptions};
use crate::components::item_action::{ItemAction, ItemContext};
use crate::components::item_columns::{INITIAL_SORT, ROW_HEIGHT, item_columns};
use crate::components::item_grid::ItemGrid;
use crate::components::selection::Selection;
use gpui::{
    AnyElement, App, Context, Entity, EventEmitter, IntoElement, Render, SharedString,
    Subscription, Window, prelude::*,
};
use oi_core::items::item_sort_config::ItemSortId;
use oi_core::items::listed_inventory::keep_unchanged;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::INVENTORY_LOCATION_ID;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::FloatThresholdId;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// How the items are shown. Settings and accounts change it.
#[derive(Clone, PartialEq)]
pub struct ItemsLook {
    pub currency: SharedString,
    pub threshold: FloatThresholdId,
    /// Off on Storage, where every item is in the same place.
    pub show_location: bool,
    /// By SteamID, while items of several accounts are in one list.
    pub account_names: Option<Rc<HashMap<String, SharedString>>>,
    /// The words a search may find an account's items by, by its SteamID.
    pub account_texts: Rc<HashMap<String, SharedString>>,
}

/// A sealed Terminal the user is asked about. It lasts as long as the list has it, and the question
/// goes with it.
pub struct SealedTerminal {
    row_key: String,
}

/// Items as a table or as cards. The page gives it the items, the filter and the view; it sorts,
/// scrolls and keeps the selection, and says with an [`ItemAction`] what was pressed in an item.
/// What it calls selected is only what the filter shows.
pub struct ItemCollection {
    look: ItemsLook,
    view: ItemViewMode,
    filter: ItemFilter,
    items: Vec<Arc<ListedItem>>,
    visible: Vec<Arc<ListedItem>>,
    selected: Vec<Arc<ListedItem>>,
    selection: Entity<Selection>,
    table: Entity<DataTable<ListedItem>>,
    grid: Entity<ItemGrid>,
    asked: Option<Entity<SealedTerminal>>,
    _watch: Subscription,
}

impl EventEmitter<ItemAction> for ItemCollection {}

impl ItemCollection {
    /// `grid_sort` is the order of the cards until the user picks another.
    pub fn new(
        look: ItemsLook,
        view: ItemViewMode,
        grid_sort: ItemSortId,
        cx: &mut Context<Self>,
    ) -> Self {
        let selection = cx.new(|_| Selection::default());
        let context = context(&look, cx);
        let options = TableOptions {
            columns: item_columns(&context),
            row_key: ListedItem::row_key,
            row_height: ROW_HEIGHT,
            initial_sort: Some(INITIAL_SORT),
        };
        let shared = selection.clone();
        let table = cx.new(|cx| DataTable::new(options, cx).selectable(shared, cx));
        let shared = selection.clone();
        let grid = cx.new(|cx| ItemGrid::new(context, grid_sort, Some(shared), cx));
        Self {
            look,
            view,
            filter: ItemFilter::default(),
            items: Vec::new(),
            visible: Vec::new(),
            selected: Vec::new(),
            _watch: cx.observe(&selection, |this, _, cx| {
                this.select(cx);
                cx.notify();
            }),
            selection,
            table,
            grid,
            asked: None,
        }
    }

    /// The items the filter leaves, in the order the server gave them.
    pub fn visible(&self) -> &[Arc<ListedItem>] {
        &self.visible
    }

    /// The ticked items among them.
    pub fn selected(&self) -> &[Arc<ListedItem>] {
        &self.selected
    }

    /// Remembers that the user is asked about `item`.
    pub fn ask_about(
        &mut self,
        item: &ListedItem,
        cx: &mut Context<Self>,
    ) -> Entity<SealedTerminal> {
        let row_key = item.row_key().to_owned();
        let asked = cx.new(|_| SealedTerminal { row_key });
        self.asked = Some(asked.clone());
        asked
    }

    fn is_sealed(&self, terminal: &SealedTerminal) -> bool {
        let mut items = self.items.iter();
        items.any(|item| {
            item.row_key() == terminal.row_key
                && item.location_id == INVENTORY_LOCATION_ID
                && item.terminal.is_some_and(|terminal| !terminal.is_active)
        })
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selection.update(cx, Selection::clear);
    }

    /// Other items, or the same ones after a refresh. The scroll position and the selection stay,
    /// and an item that says the same as before keeps what was worked out about it.
    pub fn set_items(&mut self, items: &[Arc<ListedItem>], cx: &mut Context<Self>) {
        self.items = keep_unchanged(items, &self.items);
        let asked = self.asked.take();
        self.asked = asked.filter(|asked| self.is_sealed(asked.read(cx)));
        self.apply(cx);
    }

    /// Another filter also goes back to the top.
    pub fn set_filter(&mut self, filter: ItemFilter, cx: &mut Context<Self>) {
        if filter == self.filter {
            return;
        }
        self.filter = filter;
        self.apply(cx);
        self.table.update(cx, DataTable::scroll_to_top);
        self.grid.update(cx, ItemGrid::scroll_to_top);
    }

    pub fn set_view(&mut self, view: ItemViewMode, cx: &mut Context<Self>) {
        self.view = view;
        cx.notify();
    }

    pub fn set_look(&mut self, look: ItemsLook, cx: &mut Context<Self>) {
        if look == self.look {
            return;
        }
        self.look = look;
        let context = context(&self.look, cx);
        let columns = item_columns(&context);
        self.table
            .update(cx, |table, cx| table.set_columns(columns, cx));
        self.grid
            .update(cx, |grid, cx| grid.set_context(context, cx));
        self.apply(cx);
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        let ItemsLook {
            account_texts,
            threshold,
            ..
        } = &self.look;
        self.visible = self.filter.apply(&self.items, account_texts, *threshold);
        self.table
            .update(cx, |table, cx| table.set_rows(self.visible.clone(), cx));
        self.grid
            .update(cx, |grid, cx| grid.set_items(self.visible.clone(), cx));
        self.select(cx);
        cx.notify();
    }

    fn select(&mut self, cx: &App) {
        let selection = self.selection.read(cx);
        let items = self.visible.iter().filter(|_| !selection.is_empty());
        let ticked = items.filter(|item| selection.contains(item.row_key()));
        self.selected = ticked.cloned().collect();
    }
}

fn context(look: &ItemsLook, cx: &Context<ItemCollection>) -> ItemContext {
    let collection = cx.weak_entity();
    ItemContext {
        currency: look.currency.clone(),
        threshold: look.threshold,
        show_location: look.show_location,
        account_names: look.account_names.clone(),
        act: Rc::new(move |action, _, cx| {
            // The collection is gone when this fails, and its items with it.
            let _ = collection.update(cx, |_, cx| cx.emit(action));
        }),
    }
}

impl Render for ItemCollection {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let shown: AnyElement = match self.view {
            ItemViewMode::List => self.table.clone().into_any_element(),
            ItemViewMode::Grid => self.grid.clone().into_any_element(),
        };
        shown
    }
}
