use std::ops::Deref;
use std::sync::OnceLock;

use super::highlights::item_highlights;
use super::highlights_types::ItemHighlights;
use super::item_key::item_row_key;
use super::item_search::ItemSearchText;
use super::types::ItemView;
use crate::settings::config::FloatThresholdId;

/// An item as lists hold it: the item, its row key and, once asked for, its search text and
/// highlights. The TypeScript kept those two in `WeakMap`s keyed by the item object. Lists share
/// it in an `Arc`, so a keystroke, a scroll or a sort never works them out again.
#[derive(Debug)]
pub struct ListedItem {
    item: ItemView,
    row_key: String,
    search_text: OnceLock<ItemSearchText>,
    /// One place per float threshold, so changing the setting never shows old highlights.
    highlights: [OnceLock<ItemHighlights>; FloatThresholdId::ALL.len()],
}

impl ListedItem {
    pub fn new(item: ItemView) -> Self {
        Self {
            row_key: item_row_key(&item),
            item,
            search_text: OnceLock::new(),
            highlights: [const { OnceLock::new() }; FloatThresholdId::ALL.len()],
        }
    }

    /// The item's key across accounts and locations.
    pub fn row_key(&self) -> &str {
        &self.row_key
    }

    pub fn search_text(&self) -> &ItemSearchText {
        self.search_text
            .get_or_init(|| ItemSearchText::new(&self.item))
    }

    /// Why the item is notable, with floats judged by `threshold`.
    pub fn highlights(&self, threshold: FloatThresholdId) -> &ItemHighlights {
        self.highlights[threshold as usize].get_or_init(|| item_highlights(&self.item, threshold))
    }
}

impl Deref for ListedItem {
    type Target = ItemView;

    fn deref(&self) -> &ItemView {
        &self.item
    }
}

/// Everything else follows from the item.
impl PartialEq for ListedItem {
    fn eq(&self, other: &Self) -> bool {
        self.item == other.item
    }
}

#[cfg(test)]
mod tests {
    use super::ListedItem;
    use crate::items::item_search::SearchQuery;
    use crate::items::test_items::item;
    use crate::items::types::ItemView;
    use crate::settings::config::FloatThresholdId;

    #[test]
    fn highlights_are_worked_out_once_per_threshold() {
        let rifle = ListedItem::new(ItemView {
            wear: Some(0.04),
            min_wear: Some(0.0),
            max_wear: Some(1.0),
            ..item()
        });
        let labels = |threshold| {
            let reasons = &rifle.highlights(threshold).reasons;
            reasons
                .iter()
                .map(|reason| reason.label.clone())
                .collect::<Vec<_>>()
        };
        assert!(labels(FloatThresholdId::Three).is_empty());
        assert_eq!(labels(FloatThresholdId::Five), ["Float 0.0400"]);
        assert_eq!(labels(FloatThresholdId::Ten), ["Float 0.0400"]);
        assert!(labels(FloatThresholdId::Off).is_empty());
        let first: *const _ = rifle.highlights(FloatThresholdId::Five);
        assert!(std::ptr::eq(
            first,
            rifle.highlights(FloatThresholdId::Five)
        ));
    }

    #[test]
    fn search_text_is_kept_and_covers_the_row_key() {
        let rifle = ListedItem::new(item());
        assert_eq!(rifle.row_key(), "1:inventory:item");
        let text = rifle.search_text();
        assert!(text.matches(&SearchQuery::new("1:inventory:item"), None));
        assert!(text.matches(&SearchQuery::new("CASE hard"), None));
        assert!(!text.matches(&SearchQuery::new("redline"), None));
        assert!(std::ptr::eq(text, rifle.search_text()));
    }
}
