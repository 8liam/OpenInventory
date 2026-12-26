use std::cell::OnceCell;

use super::types::{ConditionKind, OrganiserRule, PlannerItem};
use crate::utils::js_text::js_trim;

fn normalise(value: &str) -> String {
    js_trim(value).to_lowercase()
}

/// An item's texts as conditions compare them. Each is prepared the first time a condition asks,
/// and once for all the rules.
pub struct ItemTexts<'a> {
    item: &'a PlannerItem<'a>,
    category: OnceCell<String>,
    rarity: OnceCell<Option<String>>,
    collections: OnceCell<Vec<String>>,
    names: OnceCell<Vec<String>>,
}

impl<'a> ItemTexts<'a> {
    pub const fn new(item: &'a PlannerItem<'a>) -> Self {
        Self {
            item,
            category: OnceCell::new(),
            rarity: OnceCell::new(),
            collections: OnceCell::new(),
            names: OnceCell::new(),
        }
    }

    fn category(&self) -> &str {
        self.category.get_or_init(|| normalise(self.item.category))
    }

    fn rarity(&self) -> Option<&str> {
        let rarity = self
            .rarity
            .get_or_init(|| self.item.rarity_name.map(normalise));
        rarity.as_deref()
    }

    fn collections(&self) -> &[String] {
        self.collections.get_or_init(|| {
            let collections = self.item.collections.iter();
            collections.map(|name| normalise(name)).collect()
        })
    }

    /// Not trimmed: a condition looks for a part of a name.
    fn names(&self) -> &[String] {
        self.names.get_or_init(|| {
            let PlannerItem {
                name,
                market_hash_name,
                custom_name,
                ..
            } = *self.item;
            let names = [Some(name), market_hash_name, custom_name].into_iter();
            names.flatten().map(str::to_lowercase).collect()
        })
    }
}

/// A rule's conditions, ready to be held against many items.
pub struct RuleMatcher(Vec<(ConditionKind, String)>);

impl RuleMatcher {
    pub fn new(rule: &OrganiserRule) -> Self {
        let conditions = rule.conditions.iter();
        Self(
            conditions
                .map(|condition| (condition.kind, normalise(&condition.value)))
                .collect(),
        )
    }

    /// True when every condition matches.
    pub fn matches(&self, item: &ItemTexts<'_>) -> bool {
        self.0.iter().all(|(kind, wanted)| match kind {
            ConditionKind::Category => item.category() == wanted,
            ConditionKind::Rarity => item.rarity() == Some(wanted),
            ConditionKind::Collection => item.collections().contains(wanted),
            ConditionKind::Name => item.names().iter().any(|name| name.contains(wanted)),
        })
    }
}

/// Whether one item matches one rule. For many, keep the [`RuleMatcher`] and the [`ItemTexts`].
pub fn matches_rule(item: &PlannerItem<'_>, rule: &OrganiserRule) -> bool {
    RuleMatcher::new(rule).matches(&ItemTexts::new(item))
}
