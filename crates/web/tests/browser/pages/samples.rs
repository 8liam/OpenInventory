//! What the page tests share.

use crate::support::fixtures::{account_state, item, storage_snapshot};
use crate::support::{all, click, named, shows_text};
use oi_core::items::types::ItemView;
use oi_core::storage::types::{AccountState, StorageSnapshot, StorageUnit};
use serde_json::{Value, json};
use web_sys::HtmlElement;

/// Gives the lists a size, since the tests load no stylesheet.
pub const CSS: &str = "
    .absolute { position: absolute; }
    .inset-x-0 { left: 0; right: 0; }
    .overflow-auto { overflow: auto; width: 1280px; height: 600px; }";

pub fn answer(items: &[ItemView]) -> Value {
    json!({ "items": items, "currency": "USD", "priceUpdatedAt": null })
}

pub fn account(steam_id: &str, units: Vec<StorageUnit>, revision: u64) -> AccountState {
    AccountState {
        snapshot: StorageSnapshot {
            units,
            revision,
            ..storage_snapshot()
        },
        ..account_state(steam_id)
    }
}

pub fn named_item(id: &str, name: &str, location_id: &str, location_name: &str) -> ItemView {
    ItemView {
        id: id.to_owned(),
        name: name.to_owned(),
        market_hash_name: Some(name.to_owned()),
        location_id: location_id.to_owned(),
        location_name: location_name.to_owned(),
        ..item()
    }
}

/// The rows of the table, without its header.
pub fn rows(host: &HtmlElement) -> Vec<HtmlElement> {
    all(host, "[role=rowgroup] [role=row]")
}

pub fn row(host: &HtmlElement, name: &str) -> HtmlElement {
    let rows = rows(host).into_iter();
    let mut rows = rows.filter(|row| shows_text(row, name));
    rows.next()
        .unwrap_or_else(|| panic!("no row {name:?} in {}", host.inner_html()))
}

pub async fn pick(host: &HtmlElement, label: &str, option: &str) {
    click(&named(host, "[role=combobox]", label)).await;
    let options = all(host, "[role=option]");
    let option = options.iter().find(|entry| shows_text(entry, option));
    click(option.unwrap()).await;
}
