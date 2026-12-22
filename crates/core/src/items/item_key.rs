use super::types::ItemView;

/// Stable key for an item across accounts and locations (asset ids are unique, location ids only
/// per account).
pub fn item_row_key(item: &ItemView) -> String {
    format!("{}:{}:{}", item.account_id, item.location_id, item.id)
}
