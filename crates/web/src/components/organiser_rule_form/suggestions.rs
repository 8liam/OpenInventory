use oi_core::items::listed_item::ListedItem;
use oi_core::organiser::types::ConditionKind;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Known values per kind of condition, offered while typing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Suggestions {
    pub category: Vec<String>,
    pub rarity: Vec<String>,
    pub collection: Vec<String>,
}

fn unique_sorted<'a>(values: impl Iterator<Item = &'a String>) -> Vec<String> {
    let values: BTreeSet<&String> = values.filter(|value| !value.is_empty()).collect();
    values.into_iter().cloned().collect()
}

impl Suggestions {
    pub fn from_items(items: &[Arc<ListedItem>]) -> Self {
        Self {
            category: unique_sorted(items.iter().map(|item| &item.category)),
            rarity: unique_sorted(items.iter().filter_map(|item| item.rarity_name.as_ref())),
            collection: unique_sorted(items.iter().flat_map(|item| &item.collections)),
        }
    }

    /// A name is free text, so nothing is offered for one.
    pub fn of(&self, kind: ConditionKind) -> &[String] {
        match kind {
            ConditionKind::Category => &self.category,
            ConditionKind::Rarity => &self.rarity,
            ConditionKind::Collection => &self.collection,
            ConditionKind::Name => &[],
        }
    }
}
