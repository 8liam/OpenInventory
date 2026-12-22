use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use std::collections::HashSet;
use std::sync::Arc;

/// Which items are picked, by row key, and what is told when that changes.
#[derive(Clone, Copy)]
pub struct ItemSelection {
    pub selected: Signal<HashSet<String>>,
    pub on_change: Callback<HashSet<String>>,
}

impl ItemSelection {
    pub fn toggle(self, key: String) {
        let mut next = self.selected.get_untracked();
        if !next.remove(&key) {
            next.insert(key);
        }
        self.on_change.run(next);
    }

    /// Picks all of `items`, or nothing.
    pub fn toggle_all(self, items: &[Arc<ListedItem>], checked: bool) {
        let keys = items.iter().filter(|_| checked);
        let keys = keys.map(|item| item.row_key().to_owned());
        self.on_change.run(keys.collect());
    }
}
