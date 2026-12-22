use super::change::{WatchlistChange, watchlist_change};
use leptos::prelude::ArcRwSignal;
use oi_core::watchlist::types::{WatchlistEntry, WatchlistResponse};
use std::collections::HashMap;
use std::sync::Arc;

/// A watched item as the table shows it.
pub struct WatchRow {
    pub entry: WatchlistEntry,
    pub currency: String,
    pub change: WatchlistChange,
    /// Its removal was asked for. The button stays disabled until a refetched list drops the
    /// item, so it can't be removed twice.
    pub removing: ArcRwSignal<bool>,
}

impl WatchRow {
    pub fn name(&self) -> &str {
        &self.entry.item.market_hash_name
    }
}

/// The rows of a response. An item listed before keeps its row, or at least the state of its
/// removal; one that was gone in between starts afresh.
pub fn watch_rows(
    previous: Option<&Vec<Arc<WatchRow>>>,
    response: &WatchlistResponse,
) -> Vec<Arc<WatchRow>> {
    let previous: HashMap<&str, &Arc<WatchRow>> = previous
        .into_iter()
        .flatten()
        .map(|row| (row.name(), row))
        .collect();
    let row = |entry: &WatchlistEntry| {
        let before = previous.get(entry.item.market_hash_name.as_str());
        let change = watchlist_change(entry, &response.currency, &response.marketplace);
        if let Some(row) = before
            && row.entry == *entry
            && row.currency == response.currency
            && row.change == change
        {
            return Arc::clone(row);
        }
        Arc::new(WatchRow {
            entry: entry.clone(),
            currency: response.currency.clone(),
            change,
            removing: before.map_or_else(ArcRwSignal::default, |row| row.removing.clone()),
        })
    };
    response.entries.iter().map(row).collect()
}
