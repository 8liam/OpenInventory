//! Market items the user follows: describing them, searching for them and reading requests.

mod request;
mod search;

use std::collections::HashMap;

use oi_core::items::types::ItemView;
use oi_core::watchlist::types::{WatchlistCatalogItem, WatchlistEntry};

use crate::db::WatchlistRow;
use crate::items::catalog::Catalog;
use crate::prices::PriceBook;

pub use request::{
    WatchlistAdd, WatchlistError, parse_add_request, parse_query, parse_remove_request,
};
pub use search::WatchlistSearch;
pub(crate) use search::js_length;

/// One market item with its look and current price; the look is `None` for names the catalog
/// dropped.
pub fn to_catalog_item(
    market_hash_name: &str,
    catalog: &Catalog,
    book: &PriceBook,
) -> WatchlistCatalogItem {
    let look = catalog.market_item(market_hash_name).unwrap_or_default();
    WatchlistCatalogItem {
        market_hash_name: market_hash_name.to_owned(),
        image_url: look.image_url,
        rarity_color: look.rarity_color,
        price: book.price(market_hash_name),
    }
}

/// Copies held per market hash name.
pub fn count_owned<'a>(items: impl IntoIterator<Item = &'a ItemView>) -> HashMap<&'a str, u32> {
    let mut counts = HashMap::new();
    let names = items
        .into_iter()
        .filter_map(|item| item.market_hash_name.as_deref());
    for name in names {
        *counts.entry(name).or_default() += 1;
    }
    counts
}

pub fn build_watchlist_entries(
    rows: Vec<WatchlistRow>,
    catalog: &Catalog,
    book: &PriceBook,
    owned: &HashMap<&str, u32>,
) -> Vec<WatchlistEntry> {
    rows.into_iter()
        .map(|row| WatchlistEntry {
            item: to_catalog_item(&row.market_hash_name, catalog, book),
            added_at: row.added_at,
            added_price: row.added_price,
            owned_count: owned.get(&*row.market_hash_name).copied().unwrap_or(0),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use oi_core::watchlist::types::WatchlistAddedPrice;
    use serde_json::json;

    use super::*;
    use crate::test_support::{NOW, book_of, item_view};

    const KNOWN: &str = "AK-47 | Redline (Field-Tested)";

    #[test]
    fn entries_join_look_price_and_owned_count() {
        let catalog = Catalog::from_json(json!({"stickers": [{
            "name": KNOWN, "market_hash_name": KNOWN, "image": "https://cdn.example.test/ak.png",
            "rarity": {"color": "#d32ce6"},
        }]}));
        let book = book_of(&[(KNOWN, 14.2)], NOW);
        let copy = ItemView {
            market_hash_name: Some(KNOWN.to_owned()),
            ..item_view("1")
        };
        let held = [copy.clone(), item_view("2"), copy];
        let added = WatchlistAddedPrice {
            price: 10.0,
            currency: "USD".to_owned(),
            marketplace: "steam".to_owned(),
        };
        let row = |name: &str, added_at, added_price| WatchlistRow {
            market_hash_name: name.to_owned(),
            added_at,
            added_price,
        };
        let rows = vec![row(KNOWN, 1, Some(added)), row("Retired Item", 2, None)];
        let entries = build_watchlist_entries(rows, &catalog, &book, &count_owned(&held));
        assert_eq!(
            serde_json::to_value(entries).unwrap(),
            json!([
                {
                    "marketHashName": KNOWN,
                    "imageUrl": "https://cdn.example.test/ak.png",
                    "rarityColor": "#d32ce6",
                    "price": 14.2,
                    "addedAt": 1,
                    "addedPrice": {"price": 10, "currency": "USD", "marketplace": "steam"},
                    "ownedCount": 2,
                },
                {
                    "marketHashName": "Retired Item",
                    "imageUrl": null,
                    "rarityColor": null,
                    "price": null,
                    "addedAt": 2,
                    "addedPrice": null,
                    "ownedCount": 0,
                },
            ])
        );
    }
}
