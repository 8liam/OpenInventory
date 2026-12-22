use super::accounts::Accounts;
use crate::client::use_app_snapshot;
use crate::components::item_table::ItemSelection;
use crate::signals::row_memo;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::types::{StorageUnit, TransferState};
use std::collections::HashSet;
use std::sync::Arc;

type Items = Vec<Arc<ListedItem>>;

/// The picked items, and what a move of them needs to know.
#[derive(Clone, Copy)]
pub struct PageSelection {
    pub selection: ItemSelection,
    pub any: Memo<bool>,
    /// The picked items, or the last ones while the bar that shows them closes.
    pub held: Memo<Items>,
    pub units: Memo<Vec<StorageUnit>>,
    pub account_name: Memo<Option<String>>,
    pub busy: Memo<bool>,
}

pub fn use_selection(rows: Memo<Items>, accounts: Accounts) -> PageSelection {
    let snapshot = use_app_snapshot();
    let picked = RwSignal::new(HashSet::<String>::new());
    // Only rows on screen count as selected: a filter that hides a row also drops it from the
    // move.
    let items = row_memo(move |_| {
        let picked = picked.read();
        if picked.is_empty() {
            return Vec::new();
        }
        let rows = rows.read();
        let rows = rows.iter().filter(|item| picked.contains(item.row_key()));
        rows.cloned().collect()
    });
    let visible = Memo::new(move |_| {
        let items = items.read();
        let keys = items.iter().map(|item| item.row_key().to_owned());
        keys.collect::<HashSet<_>>()
    });
    let any = Memo::new(move |_| !items.read().is_empty());
    let held = row_memo(move |before| {
        let items = items.read();
        if items.is_empty() { before } else { &items }.to_vec()
    });
    // Moves act on one account: its own units are the destinations. Mixed selections are refused
    // by the bar.
    let account_id = Memo::new(move |_| held.read().first().map(|item| item.account_id.clone()));
    let units = Memo::new(move |_| {
        let snapshot = snapshot.read();
        let account_id = account_id.get()?;
        let mut accounts = snapshot.accounts.iter();
        let account = accounts.find(|account| account.account.steam_id == account_id)?;
        Some(account.snapshot.units.clone())
    });
    let account_name = Memo::new(move |_| {
        let known = accounts.known.read();
        let account = known.get(&account_id.get()?)?;
        (known.len() > 1).then(|| account.name.clone())
    });
    let busy = Memo::new(move |_| {
        let snapshot = snapshot.read();
        let held = held.read();
        let moving = |id: &str| {
            let mut accounts = snapshot.accounts.iter();
            accounts.any(|account| {
                account.account.steam_id == id
                    && matches!(account.snapshot.transfer, TransferState::Running { .. })
            })
        };
        let ids: HashSet<&str> = held.iter().map(|item| item.account_id.as_str()).collect();
        ids.into_iter().any(moving)
    });
    PageSelection {
        selection: ItemSelection {
            selected: visible.into(),
            on_change: Callback::new(move |next| picked.set(next)),
        },
        any,
        held,
        units: Memo::new(move |_| units.get().unwrap_or_default()),
        account_name,
        busy,
    }
}
