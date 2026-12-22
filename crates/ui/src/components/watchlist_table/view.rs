use super::change::watchlist_change;
use super::columns::{WatchRow, watchlist_columns};
use super::config::{INITIAL_SORT, ROW_HEIGHT};
use crate::components::data_table::{DataTable, TableOptions};
use crate::components::load_error::failure_note;
use crate::state::post_json;
use gpui::{
    Context, Entity, EventEmitter, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use oi_core::copy::watchlist::remove_failed;
use oi_core::storage::config::storage_api;
use oi_core::watchlist::types::{WatchlistRemoveRequest, WatchlistResponse};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

/// The server took an item off the list, which it does not push.
pub struct WatchlistRemoved;

pub struct WatchlistTable {
    list: Rc<WatchlistResponse>,
    table: Entity<DataTable<WatchRow>>,
    /// What cannot be removed again, because it is on its way out. A row stays here until a list
    /// without it arrives.
    removing: HashSet<String>,
    error: Option<SharedString>,
}

impl EventEmitter<WatchlistRemoved> for WatchlistTable {}

impl WatchlistTable {
    pub fn new(list: Rc<WatchlistResponse>, cx: &mut Context<Self>) -> Self {
        let options = TableOptions {
            columns: watchlist_columns(&cx.weak_entity()),
            row_key: WatchRow::key,
            row_height: ROW_HEIGHT,
            initial_sort: Some(INITIAL_SORT),
        };
        let table = Self {
            list,
            table: cx.new(|cx| DataTable::new(options, cx)),
            removing: HashSet::new(),
            error: None,
        };
        table.fill(cx);
        table
    }

    /// The list, fetched again.
    pub fn show(&mut self, list: Rc<WatchlistResponse>, cx: &mut Context<Self>) {
        let entries = list.entries.iter();
        let listed: HashSet<_> = entries.map(|entry| &entry.item.market_hash_name).collect();
        self.removing.retain(|name| listed.contains(name));
        self.list = list;
        self.fill(cx);
    }

    fn fill(&self, cx: &mut Context<Self>) {
        let WatchlistResponse {
            entries,
            currency,
            marketplace,
            ..
        } = &*self.list;
        let shown = SharedString::from(currency.clone());
        let rows = entries.iter().map(|entry| {
            Arc::new(WatchRow {
                change: watchlist_change(entry, currency, marketplace),
                currency: shown.clone(),
                is_removing: self.removing.contains(&entry.item.market_hash_name),
                entry: entry.clone(),
            })
        });
        let rows = rows.collect();
        self.table.update(cx, |table, cx| table.set_rows(rows, cx));
    }

    pub(super) fn remove(&mut self, name: &str, cx: &mut Context<Self>) {
        // A second click can come before the button is drawn as disabled.
        if !self.removing.insert(name.to_owned()) {
            return;
        }
        self.error = None;
        self.fill(cx);
        let request = WatchlistRemoveRequest {
            market_hash_name: name.to_owned(),
        };
        let answer = post_json(storage_api::WATCHLIST_REMOVE.to_owned(), &request, cx);
        let name = request.market_hash_name;
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // The page may be gone by now.
            let _ = this.update(cx, |this, cx| {
                match answer {
                    Ok(()) => cx.emit(WatchlistRemoved),
                    Err(error) => {
                        this.error = Some(remove_failed(&name, &error.to_string()).into());
                        this.removing.remove(&name);
                        this.fill(cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl Render for WatchlistTable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let error = self.error.clone();
        let error = error.map(|message| failure_note("remove-error", message, cx).mb(px(8.0)));
        div()
            .flex()
            .flex_1()
            .flex_col()
            .children(error)
            .child(self.table.clone())
    }
}
