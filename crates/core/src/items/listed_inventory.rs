use std::collections::HashMap;
use std::sync::Arc;

use serde::Deserialize;

use super::listed_item::ListedItem;
use super::types::InventoryResponse;

/// An `InventoryResponse` as pages read it: every item ready to be shared with lists.
#[derive(Debug, Deserialize)]
#[serde(from = "InventoryResponse")]
pub struct ListedInventory {
    pub items: Vec<Arc<ListedItem>>,
    pub currency: String,
    pub price_updated_at: Option<i64>,
}

impl From<InventoryResponse> for ListedInventory {
    fn from(response: InventoryResponse) -> Self {
        let items = response.items.into_iter();
        Self {
            items: items.map(|item| Arc::new(ListedItem::new(item))).collect(),
            currency: response.currency,
            price_updated_at: response.price_updated_at,
        }
    }
}

/// `items`, with the ones that say the same as `before` swapped for those from `before`. Rows are
/// told apart by their `Arc`, so a refetch then redraws only what changed, and what was worked
/// out about the others (search text, highlights) is kept.
pub fn keep_unchanged(
    items: &[Arc<ListedItem>],
    before: &[Arc<ListedItem>],
) -> Vec<Arc<ListedItem>> {
    let known: HashMap<&str, &Arc<ListedItem>> =
        before.iter().map(|item| (item.row_key(), item)).collect();
    let kept = |item: &Arc<ListedItem>| {
        let same = known.get(item.row_key()).filter(|known| ***known == *item);
        Arc::clone(same.unwrap_or(&item))
    };
    items.iter().map(kept).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::test_items::item;
    use crate::items::types::ItemView;

    fn listed(id: &str, price: f64) -> Arc<ListedItem> {
        Arc::new(ListedItem::new(ItemView {
            id: id.to_owned(),
            price: Some(price),
            ..item()
        }))
    }

    #[test]
    fn a_refetch_keeps_the_items_that_say_the_same() {
        let before = [listed("a", 1.0), listed("b", 2.0)];
        let now = [listed("b", 2.0), listed("a", 9.0), listed("c", 3.0)];
        let kept = keep_unchanged(&now, &before);
        assert!(Arc::ptr_eq(&kept[0], &before[1]));
        assert!(Arc::ptr_eq(&kept[1], &now[1]));
        assert!(Arc::ptr_eq(&kept[2], &now[2]));
    }

    #[test]
    fn reads_the_response_the_server_sends() {
        let response = InventoryResponse {
            items: vec![item()],
            currency: "USD".to_owned(),
            price_updated_at: Some(5),
        };
        let json = serde_json::to_string(&response).unwrap();
        let listed: ListedInventory = serde_json::from_str(&json).unwrap();
        assert_eq!(**listed.items[0], response.items[0]);
        assert_eq!(listed.currency, "USD");
        assert_eq!(listed.price_updated_at, Some(5));
    }
}
