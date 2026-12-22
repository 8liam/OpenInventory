use gpui::SharedString;
use oi_core::items::item_search::SearchQuery;
use oi_core::items::listed_item::ListedItem;
use oi_core::settings::config::FloatThresholdId;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// One place of one account. The ids of places repeat: every inventory is called "inventory".
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    pub account_id: String,
    pub location_id: String,
}

/// Which items are shown. The default shows them all.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemFilter {
    pub query: String,
    /// The accounts of a label, or a single one.
    pub accounts: Option<HashSet<String>>,
    pub place: Option<Place>,
    pub category: Option<String>,
    pub highlights_only: bool,
}

impl ItemFilter {
    /// `account_texts` are the words a search may find an account's items by, by its SteamID.
    pub fn apply(
        &self,
        items: &[Arc<ListedItem>],
        account_texts: &HashMap<String, SharedString>,
        threshold: FloatThresholdId,
    ) -> Vec<Arc<ListedItem>> {
        let query = SearchQuery::new(&self.query);
        let is_shown = |item: &&Arc<ListedItem>| {
            let account_text = account_texts.get(&item.account_id);
            self.is_from(item)
                && self
                    .category
                    .as_ref()
                    .is_none_or(|category| *category == item.category)
                && (!self.highlights_only || !item.highlights(threshold).reasons.is_empty())
                && item
                    .search_text()
                    .matches(&query, account_text.map(AsRef::as_ref))
        };
        items.iter().filter(is_shown).cloned().collect()
    }

    fn is_from(&self, item: &ListedItem) -> bool {
        let of_account = |accounts: &HashSet<String>| accounts.contains(&item.account_id);
        let in_place = |place: &Place| {
            place.account_id == item.account_id && place.location_id == item.location_id
        };
        self.accounts.as_ref().is_none_or(of_account) && self.place.as_ref().is_none_or(in_place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_items::test_item;
    use oi_core::items::types::ItemView;

    fn item(id: &str, change: impl FnOnce(&mut ItemView)) -> Arc<ListedItem> {
        let mut item = test_item(id, "AK-47 | Redline");
        change(&mut item);
        Arc::new(ListedItem::new(item))
    }

    /// The ids of what `filter` leaves of four items.
    fn shown(filter: &ItemFilter) -> String {
        let items = [
            item("a", |_| {}),
            item("b", |item| "2".clone_into(&mut item.account_id)),
            item("c", |item| "unit".clone_into(&mut item.location_id)),
            item("d", |item| {
                "Knife".clone_into(&mut item.category);
                (item.wear, item.min_wear, item.max_wear) = (Some(0.001), Some(0.0), Some(1.0));
            }),
        ];
        let texts = HashMap::from([("2".to_owned(), "Trading".into())]);
        let left = filter.apply(&items, &texts, FloatThresholdId::Three);
        left.iter().map(|item| item.id.as_str()).collect()
    }

    #[test]
    fn everything_is_shown_until_something_is_chosen() {
        assert_eq!(shown(&ItemFilter::default()), "abcd");
    }

    #[test]
    fn a_place_belongs_to_one_account() {
        let filter = ItemFilter {
            place: Some(Place {
                account_id: "1".to_owned(),
                location_id: "inventory".to_owned(),
            }),
            ..ItemFilter::default()
        };
        assert_eq!(shown(&filter), "ad");
    }

    #[test]
    fn every_choice_narrows_the_list() {
        let accounts = Some(HashSet::from(["1".to_owned()]));
        let rifles = ItemFilter {
            accounts,
            category: Some("Rifle".to_owned()),
            ..ItemFilter::default()
        };
        assert_eq!(shown(&rifles), "ac");
        let notable = ItemFilter {
            highlights_only: true,
            ..ItemFilter::default()
        };
        assert_eq!(shown(&notable), "d");
    }

    #[test]
    fn a_search_finds_items_by_their_account_too() {
        let search = |query: &str| {
            shown(&ItemFilter {
                query: query.to_owned(),
                ..ItemFilter::default()
            })
        };
        assert_eq!(search(" REDLINE "), "abcd");
        assert_eq!(search("trading"), "b");
        assert_eq!(search("nothing"), "");
    }
}
