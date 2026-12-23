//! What is asked of the server. The account comes on top.

use crate::components::tradeup_finder_controls::FinderFilters;
use oi_core::storage::config::storage_api;

const ID_SEPARATOR: &str = ",";

/// The skins of a rarity that can go into a trade-up. `prices` is the settings' price query.
pub fn candidates(rarity: &str, prices: &str) -> String {
    format!("{}?rarity={rarity}&{prices}", storage_api::TRADE_UP)
}

/// What the items with these ids can turn into, or `None` without any.
pub fn odds(rarity: &str, ids: &[String], prices: &str) -> Option<String> {
    let path = storage_api::TRADE_UP_ODDS;
    let joined = ids.join(ID_SEPARATOR);
    (!ids.is_empty()).then(|| format!("{path}?rarity={rarity}&ids={joined}&{prices}"))
}

/// The best contracts there are.
pub fn finder(rarity: &str, filters: FinderFilters, prices: &str) -> String {
    let path = storage_api::TRADE_UP_FINDER;
    let stat_trak = filters.stat_trak.as_str();
    let storage = filters.include_storage;
    format!("{path}?rarity={rarity}&statTrak={stat_trak}&includeStorage={storage}&{prices}")
}
