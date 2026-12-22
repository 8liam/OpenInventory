//! What can go into a trade-up, and what of it was picked. The server checks the rules again.

use oi_core::items::listed_item::ListedItem;
use oi_core::items::tradeup_types::TradeUpCandidates;
use std::collections::HashSet;
use std::sync::Arc;

/// The skins of one rarity, cheapest first.
pub struct Candidates {
    pub items: Vec<Arc<ListedItem>>,
    /// How many a trade-up of this rarity takes.
    pub input_count: usize,
    pub currency: String,
}

impl From<&TradeUpCandidates> for Candidates {
    fn from(found: &TradeUpCandidates) -> Self {
        let items = found.candidates.iter().cloned();
        Self {
            items: items.map(ListedItem::new).map(Arc::new).collect(),
            input_count: found.input_count as usize,
            currency: found.currency.clone(),
        }
    }
}

impl Candidates {
    /// The cheapest that go together: StatTrak or not, as the cheapest of all is.
    pub fn cheapest(&self) -> Vec<String> {
        let Some(first) = self.items.first() else {
            return Vec::new();
        };
        let mut items = self.items.iter().filter(|item| alike(item, first));
        let picks = items.by_ref().take(self.input_count);
        picks.map(|item| item.id.clone()).collect()
    }

    /// Those of `ids` that are still there, each once and in the same order.
    pub fn available(&self, ids: &[String]) -> Vec<String> {
        let mut left: HashSet<&str> = self.items.iter().map(|item| item.id.as_str()).collect();
        let there = ids
            .iter()
            .filter(|id| left.remove(id.as_str()) || !id.is_empty());
        there.cloned().collect()
    }

    /// The places of the skins with `needle` in their name. It is in lower case.
    pub fn matching(&self, needle: &str) -> Vec<usize> {
        let items = self.items.iter().enumerate();
        let found = items.filter(|(_, item)| item.name.to_lowercase().contains(needle));
        found.map(|(index, _)| index).collect()
    }
}

fn alike(one: &ListedItem, other: &ListedItem) -> bool {
    one.is_stat_trak == other.is_stat_trak
}

/// What was picked of the candidates.
#[derive(Default)]
pub struct Picks {
    ids: HashSet<String>,
    /// In the order of the candidates, not of the picking.
    pub items: Vec<Arc<ListedItem>>,
    is_full: bool,
}

impl Picks {
    pub fn new(candidates: &Candidates, ids: &[String]) -> Self {
        let ids: HashSet<String> = ids.iter().cloned().collect();
        let items = candidates.items.iter();
        let items: Vec<_> = items
            .filter(|item| ids.contains(&item.id))
            .cloned()
            .collect();
        Self {
            is_full: items.len() >= candidates.input_count,
            ids,
            items,
        }
    }

    pub fn contains(&self, item: &ListedItem) -> bool {
        self.ids.contains(&item.id)
    }

    /// Whether pressing `item` does something: takes it out, or puts it in when there is a place
    /// left and the others are StatTrak like it or not, like it.
    pub fn may_toggle(&self, item: &ListedItem) -> bool {
        let fits = || {
            let first = self.items.first();
            !self.is_full && first.is_none_or(|first| alike(first, item) || !self.is_full)
        };
        self.contains(item) || fits()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_items::test_item;

    fn candidates(stat_trak: &[bool], input_count: usize) -> Candidates {
        let items = stat_trak.iter().enumerate().map(|(index, is_stat_trak)| {
            let mut item = test_item(&index.to_string(), "AK-47 | Redline");
            item.is_stat_trak = *is_stat_trak;
            Arc::new(ListedItem::new(item))
        });
        Candidates {
            items: items.collect(),
            input_count,
            currency: "USD".to_owned(),
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn the_cheapest_are_all_of_the_first_ones_kind() {
        let kinds = [true, false, true, false, true, true];
        assert_eq!(candidates(&kinds, 3).cheapest(), ids(&["0", "2", "4"]));
        assert_eq!(candidates(&kinds[1..], 3).cheapest(), ids(&["0", "2"]));
        assert!(candidates(&[], 3).cheapest().is_empty());
    }

    #[test]
    fn picks_that_are_gone_or_there_twice_are_dropped() {
        let list = candidates(&[false; 3], 3);
        let picked = ids(&["2", "9", "0", "2"]);
        assert_eq!(list.available(&picked), ids(&["2", "0"]));
        let picks = Picks::new(&list, &picked);
        let shown: Vec<_> = picks.items.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(shown, ["0", "2"]);
    }

    #[test]
    fn one_kind_goes_in_until_it_is_full() {
        let list = candidates(&[false, true, false, false], 2);
        let may = |picked: &[&str]| -> Vec<bool> {
            let picks = Picks::new(&list, &ids(picked));
            let items = list.items.iter();
            items.map(|item| picks.may_toggle(item)).collect()
        };
        assert_eq!(may(&[]), [true, true, true, true]);
        assert_eq!(may(&["0"]), [true, false, true, true]);
        assert_eq!(may(&["1"]), [false, true, false, false]);
        assert_eq!(may(&["0", "3"]), [true, false, false, true]);
    }
}
