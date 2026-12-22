use crate::assets::icons;
use crate::components::empty_state::empty_state;
use crate::components::load_error::load_error;
use crate::components::page_header::{page_header, page_title};
use crate::components::text::text;
use crate::components::watchlist_search::{WatchlistAdded, WatchlistSearch};
use crate::components::watchlist_table::{WatchlistRemoved, WatchlistTable};
use crate::state::{AppState, Remote, RemoteData};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*,
    px,
};
use oi_core::copy::common::LOADING;
use oi_core::copy::watchlist::{EMPTY_BODY, EMPTY_TITLE, PAGE_DESCRIPTION, PAGE_TITLE};
use oi_core::storage::config::storage_api;
use oi_core::watchlist::types::WatchlistResponse;
use std::rc::Rc;

/// Market items the user follows, owned or not. The list is the same whichever account is in view.
pub struct WatchlistPage {
    app: Entity<AppState>,
    remote: Entity<Remote<WatchlistResponse>>,
    search: Entity<WatchlistSearch>,
    list: Option<Rc<WatchlistResponse>>,
    /// While there is something on the list. It remembers the sort.
    table: Option<Entity<WatchlistTable>>,
    /// Of the last snapshot that was looked at.
    seen_revision: u64,
    /// The revision the list is asked for. It only grows, so that a server that counts from the
    /// start again and an item that was added cannot cancel each other out.
    refetches: u64,
    _watches: [Subscription; 3],
}

impl WatchlistPage {
    pub fn new(app: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let remote = cx.new(|cx| Remote::new(app.clone(), cx));
        let search = cx.new(|cx| WatchlistSearch::new(app.clone(), window, cx));
        let watches = [
            cx.observe(&app, |this, _, cx| {
                this.sync(cx);
                cx.notify();
            }),
            cx.observe(&remote, |this, _, cx| {
                this.show(cx);
                cx.notify();
            }),
            cx.subscribe(&search, |this, _, _: &WatchlistAdded, cx| this.refetch(cx)),
        ];
        let mut page = Self {
            seen_revision: app.read(cx).global_revision(),
            app,
            remote,
            search,
            list: None,
            table: None,
            refetches: 0,
            _watches: watches,
        };
        page.sync(cx);
        page.show(cx);
        page
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let revision = app.global_revision();
        if revision != self.seen_revision {
            self.seen_revision = revision;
            self.refetches += 1;
        }
        let path = format!(
            "{}?{}",
            storage_api::WATCHLIST,
            app.settings().price_query()
        );
        let refetches = self.refetches;
        self.remote
            .update(cx, |remote, cx| remote.sync(Some(path), refetches, cx));
    }

    /// The server pushes nothing for what this page changes.
    fn refetch(&mut self, cx: &mut Context<Self>) {
        self.refetches += 1;
        self.sync(cx);
    }

    /// Passes a list that arrived on to the search and the table.
    fn show(&mut self, cx: &mut Context<Self>) {
        let list = match self.remote.read(cx).data(cx) {
            RemoteData::Ready(list) => Some(list),
            RemoteData::Loading | RemoteData::Error { .. } => None,
        };
        if list.as_ref().map(Rc::as_ptr) == self.list.as_ref().map(Rc::as_ptr) {
            return;
        }
        self.list.clone_from(&list);
        let entries = list.iter().flat_map(|list| &list.entries);
        let watched = entries.map(|entry| entry.item.market_hash_name.clone());
        let watched = watched.collect();
        self.search
            .update(cx, |search, cx| search.set_watched(watched, cx));
        let table = self.table.take();
        self.table = list.filter(|list| !list.entries.is_empty()).map(|list| {
            if let Some(table) = table {
                table.update(cx, |table, cx| table.show(list, cx));
                return table;
            }
            let table = cx.new(|cx| WatchlistTable::new(list, cx));
            cx.subscribe(&table, |this, _, _: &WatchlistRemoved, cx| this.refetch(cx))
                .detach();
            table
        });
    }

    fn body(&self, cx: &App) -> AnyElement {
        if let Some(table) = &self.table {
            return table.clone().into_any_element();
        }
        match self.remote.read(cx).data(cx) {
            RemoteData::Loading => text(LOADING)
                .type_sm()
                .text_color(colors(cx).muted_foreground)
                .into_any_element(),
            RemoteData::Error { message, retrying } => {
                let remote = self.remote.clone();
                let retry = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    remote.update(cx, Remote::retry);
                };
                load_error(message, retrying, retry, cx).into_any_element()
            }
            RemoteData::Ready(_) => {
                empty_state(icons::EYE, EMPTY_TITLE, EMPTY_BODY, cx).into_any_element()
            }
        }
    }
}

impl Render for WatchlistPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = Viewport::of(window);
        let gap = px(if viewport.is_medium_up() { 20.0 } else { 16.0 });
        let padding = viewport.page_padding();
        let title = page_title(PAGE_TITLE, None, cx);
        let header = page_header(title, PAGE_DESCRIPTION.to_owned(), [], window, cx);
        // On a short window, or below a long list of results, the whole page scrolls. It takes the
        // padding around it, or it would cut the focus rings at its edge.
        div()
            .id("watchlist")
            .flex()
            .flex_1()
            .flex_col()
            .min_h(px(0.0))
            .gap(gap)
            .mx(-padding)
            .mb(-padding)
            .px(padding)
            .pb(padding)
            .overflow_y_scroll()
            .child(header.flex_none())
            .child(self.search.clone())
            .child(div().flex().flex_1().flex_col().child(self.body(cx)))
    }
}
