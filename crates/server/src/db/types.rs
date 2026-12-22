use std::sync::Arc;

use oi_core::watchlist::types::WatchlistAddedPrice;
use oi_steam::GcItem;

/// What an account's items were worth at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueSnapshot {
    pub taken_at: i64,
    pub total_value: f64,
    pub inventory_value: f64,
    pub storage_value: f64,
    pub item_count: u32,
}

/// The series a snapshot belongs to. `currency` also names the marketplace, except for the one
/// that predates the choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotKey<'a> {
    pub steam_id: &'a str,
    pub currency: &'a str,
}

/// The stored contents of one storage unit.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredUnit {
    pub unit_id: String,
    /// How many items Steam said the unit held when these were read.
    pub item_count: u32,
    pub items: Vec<Arc<GcItem>>,
}

/// A stored watchlist entry; image, rarity and current price are joined in at read time.
#[derive(Clone, Debug, PartialEq)]
pub struct WatchlistRow {
    pub market_hash_name: String,
    pub added_at: i64,
    pub added_price: Option<WatchlistAddedPrice>,
}
