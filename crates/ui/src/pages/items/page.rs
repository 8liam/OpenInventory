use super::accounts::known_accounts;
use super::filters::Filters;
use crate::components::empty_state::filtered_empty;
use crate::components::item_collection::ItemCollection;
use crate::components::item_table_skeleton::item_table_skeleton;
use crate::components::load_error::load_error;
use crate::components::page_header::{page_header, page_title};
use crate::components::skeleton::loading_region;
use crate::components::text::paragraph;
use crate::components::text_field::{FieldOptions, TextField, TextFieldEvent};
use crate::components::transfer_bar::{self, TransferBar};
use crate::pages::item_list::{act, look, sync_bar};
use crate::state::{AppState, Remote, RemoteData, Scope};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use oi_core::copy::common::SEARCH_PLACEHOLDER;
use oi_core::copy::items::{
    CLEAR_FILTERS, DESCRIPTION, NO_HIGHLIGHT_MATCHES, NO_ITEMS, NO_MATCHES, NO_MATCHES_BODY, TITLE,
};
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::storage::config::storage_api;
use std::rc::Rc;

pub struct ItemsPage {
    pub(super) app: Entity<AppState>,
    remote: Entity<Remote<ListedInventory>>,
    /// What is on screen; `None` while it loads or after it failed.
    pub(super) inventory: Option<Rc<ListedInventory>>,
    pub(super) filters: Filters,
    pub(super) search: Entity<TextField>,
    /// The search of the last link that was followed here. Typing does not change it.
    linked_search: SharedString,
    pub(super) collection: Entity<ItemCollection>,
    bar: Entity<TransferBar>,
    _watches: [Subscription; 6],
}

impl ItemsPage {
    pub fn new(app: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let remote = cx.new(|cx| Remote::new(app.clone(), cx));
        let state = app.read(cx);
        let shown = look(state, state.currency().into(), true);
        let (view, sort) = (state.item_view(), state.settings().default_sort);
        let collection = cx.new(|cx| ItemCollection::new(shown, view, sort, cx));
        let bar = cx.new(TransferBar::new);
        let linked_search = app.read(cx).items_search().clone();
        let options = FieldOptions {
            placeholder: SEARCH_PLACEHOLDER.into(),
            ..FieldOptions::new(SEARCH_PLACEHOLDER)
        };
        let search = cx.new(|cx| TextField::new(options, linked_search.clone(), window, cx));
        let watches = [
            cx.observe_in(&app, window, Self::on_app),
            cx.observe(&remote, |this, _, cx| this.sync_items(cx)),
            cx.observe(&collection, |this, collection, cx| {
                sync_bar(&this.app, &collection, &this.bar, cx);
                cx.notify();
            }),
            cx.subscribe_in(
                &collection,
                window,
                |this, collection, action, window, cx| {
                    act(action, &this.app, collection, this.currency(cx), window, cx);
                },
            ),
            transfer_bar::connect(&app, &collection, &bar, window, cx),
            cx.subscribe(&search, |this, _, event, cx| {
                if let TextFieldEvent::Changed(query) = event {
                    this.filters.query = query.to_string();
                    this.refilter(cx);
                }
            }),
        ];
        let mut page = Self {
            app,
            remote,
            inventory: None,
            filters: Filters::searching(&linked_search),
            search,
            linked_search,
            collection,
            bar,
            _watches: watches,
        };
        page.sync(cx);
        page.sync_items(cx);
        page
    }

    fn on_app(&mut self, app: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) {
        let linked = app.read(cx).items_search().clone();
        if linked != self.linked_search {
            self.filters.query = linked.to_string();
            self.search
                .update(cx, |search, cx| search.set_text(linked.clone(), window, cx));
            self.linked_search = linked;
            self.refilter(cx);
        }
        self.sync(cx);
        cx.notify();
    }

    /// The one the prices are in, which lags behind the setting while other prices load.
    fn currency(&self, cx: &App) -> SharedString {
        match &self.inventory {
            Some(inventory) => inventory.currency.clone().into(),
            None => self.app.read(cx).currency().into(),
        }
    }

    /// Follows the settings and the accounts.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let query = app.settings().price_query();
        let path = app.scoped_path(&format!("{}?{query}", storage_api::ITEMS));
        let (revision, view) = (app.revision(), app.item_view());
        let (accounts, is_all) = (known_accounts(app), app.scope() == Some(Scope::All));
        let look = look(app, self.currency(cx), true);
        self.remote
            .update(cx, |remote, cx| remote.sync(path, revision, cx));
        self.collection.update(cx, |collection, cx| {
            collection.set_look(look, cx);
            collection.set_view(view, cx);
        });
        if self.filters.set_accounts(accounts, is_all) {
            self.refilter(cx);
        }
        sync_bar(&self.app, &self.collection, &self.bar, cx);
    }

    /// Takes over what was loaded.
    fn sync_items(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let inventory = match self.remote.read(cx).data(cx) {
            RemoteData::Ready(inventory) => Some(inventory),
            RemoteData::Loading | RemoteData::Error { .. } => None,
        };
        let is_same = match (&self.inventory, &inventory) {
            (Some(before), Some(now)) => Rc::ptr_eq(before, now),
            (None, None) => true,
            _ => false,
        };
        if is_same {
            return;
        }
        self.inventory = inventory;
        let look = look(self.app.read(cx), self.currency(cx), true);
        let items = self.inventory.as_ref();
        let items = items.map_or_else(Vec::new, |inventory| inventory.items.clone());
        self.collection.update(cx, |collection, cx| {
            collection.set_look(look, cx);
            collection.set_items(&items, cx);
        });
        self.filters.set_items(items);
        self.refilter(cx);
    }

    /// Shows what the filters leave now.
    pub(super) fn refilter(&mut self, cx: &mut Context<Self>) {
        let filter = self.filters.filter();
        self.collection
            .update(cx, |collection, cx| collection.set_filter(filter, cx));
        cx.notify();
    }

    fn clear_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filters.clear();
        self.search
            .update(cx, |search, cx| search.set_text("", window, cx));
        self.refilter(cx);
    }

    fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        if !self.collection.read(cx).visible().is_empty() {
            return self.collection.clone().into_any_element();
        }
        if !self.filters.is_active() {
            let words = paragraph(NO_ITEMS, None);
            return words
                .text_color(colors(cx).muted_foreground)
                .into_any_element();
        }
        let title = if self.filters.highlights_only {
            NO_HIGHLIGHT_MATCHES
        } else {
            NO_MATCHES
        };
        let clear = cx.listener(|this, _, window, cx| this.clear_filters(window, cx));
        filtered_empty(title, NO_MATCHES_BODY, CLEAR_FILTERS, clear, cx).into_any_element()
    }

    fn body(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.inventory.is_some() {
            return self.list(cx);
        }
        match self.remote.read(cx).data(cx) {
            RemoteData::Error { message, retrying } => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.remote.update(cx, Remote::retry);
                });
                load_error(message, retrying, retry, cx).into_any_element()
            }
            RemoteData::Loading | RemoteData::Ready(_) => {
                let is_all = self.app.read(cx).scope() == Some(Scope::All);
                loading_region(item_table_skeleton(true, is_all, window, cx)).into_any_element()
            }
        }
    }
}

impl Render for ItemsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = if Viewport::of(window).is_medium_up() {
            20.0
        } else {
            16.0
        };
        let controls = self.controls(window, cx);
        let title = page_title(TITLE, self.app.read(cx).single_account_label(), cx);
        let header = page_header(title, DESCRIPTION.to_owned(), controls, window, cx);
        div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .flex_col()
            .gap(px(gap))
            .child(header)
            .child(self.bar.clone())
            .child(self.body(window, cx))
    }
}
