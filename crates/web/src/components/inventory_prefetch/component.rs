use super::config::PRELOADED_ITEMS;
use crate::client::{preload_images, use_remote_data, use_scoped_accounts, use_scoped_path};
use crate::stores::SETTINGS;
use leptos::prelude::*;
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::AuthStatus;

/// Fetches the inventory once up front (filling the page cache) and warms its first item images.
#[component]
pub fn InventoryPrefetch() -> impl IntoView {
    let scoped = use_scoped_accounts();
    let path = use_scoped_path(Signal::derive(|| {
        format!(
            "{}?{}",
            storage_api::ITEMS,
            SETTINGS.with(Settings::price_query)
        )
    }));
    // Wait for a connected account: the revision is fixed, so a refused request would never be
    // retried.
    let any_ready = Memo::new(move |_| {
        let scoped = scoped.read();
        let mut accounts = scoped.iter();
        accounts.any(|account| account.snapshot.auth.status() == AuthStatus::Ready)
    });
    let path = Signal::derive(move || path.get().filter(|_| any_ready.get()));
    // Read as the pages read it, or they would not find it in the cache.
    // Fixed revision: fetch on load and when prices change, never on every push.
    let inventory = use_remote_data::<ListedInventory>(path, Signal::stored(0)).ready();
    Effect::new(move |_| {
        if let Some(inventory) = inventory.get() {
            let items = inventory.items.iter().take(PRELOADED_ITEMS);
            preload_images(items.filter_map(|item| item.image_url.clone()));
        }
    });
}
