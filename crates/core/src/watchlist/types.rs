//! Watchlist wire contract, shared by the server and the `/watchlist` page. The watchlist is
//! global (not per account): it tracks market items by market hash name, owned or not, priced from
//! the same price book as the rest of the app.

use serde::{Deserialize, Serialize};

use crate::utils::js_number;

/// One market item as the catalog and price book know it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistCatalogItem {
    pub market_hash_name: String,
    pub image_url: Option<String>,
    pub rarity_color: Option<String>,
    /// Current price in the requested currency and marketplace; `None` when the feed has none.
    #[serde(serialize_with = "js_number::serialize_option")]
    pub price: Option<f64>,
}

/// The price recorded when the item was added, in the scope it was added under.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistAddedPrice {
    #[serde(serialize_with = "js_number::serialize")]
    pub price: f64,
    pub currency: String,
    pub marketplace: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistEntry {
    #[serde(flatten)]
    pub item: WatchlistCatalogItem,
    pub added_at: i64,
    /// `None` when the item had no price at the time it was added.
    pub added_price: Option<WatchlistAddedPrice>,
    /// Copies held across all ready accounts (inventory and storage units).
    pub owned_count: u32,
}

/// `GET /api/watchlist?currency=&marketplace=`
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistResponse {
    pub entries: Vec<WatchlistEntry>,
    pub currency: String,
    /// The marketplace these prices come from; compare `added_price` against this, not settings.
    pub marketplace: String,
    pub price_updated_at: i64,
}

/// `GET /api/watchlist/search?q=&currency=&marketplace=`
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WatchlistSearchResponse {
    pub results: Vec<WatchlistCatalogItem>,
    pub currency: String,
}

/// `POST /api/watchlist/add`. The server records the current price in this scope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistAddRequest {
    pub market_hash_name: String,
    pub currency: String,
    pub marketplace: String,
}

/// `POST /api/watchlist/remove`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistRemoveRequest {
    pub market_hash_name: String,
}
