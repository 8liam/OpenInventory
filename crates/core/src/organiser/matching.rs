use super::types::{ConditionKind, OrganiserRule, PlannerItem, RuleCondition};
use crate::utils::js_text::js_trim;

fn normalise(value: &str) -> String {
    js_trim(value).to_lowercase()
}

pub fn matches_condition(item: &PlannerItem<'_>, condition: &RuleCondition) -> bool {
    let wanted = normalise(&condition.value);
    match condition.kind {
        ConditionKind::Category => normalise(item.category) == wanted,
        ConditionKind::Rarity => item
            .rarity_name
            .is_some_and(|name| normalise(name) == wanted),
        ConditionKind::Collection => {
            let mut collections = item.collections.iter();
            collections.any(|collection| normalise(collection) == wanted)
        }
        ConditionKind::Name => [Some(item.name), item.market_hash_name, item.custom_name]
            .into_iter()
            .flatten()
            .any(|text| text.to_lowercase().contains(&wanted)),
    }
}

/// True when every condition matches.
pub fn matches_rule(item: &PlannerItem<'_>, rule: &OrganiserRule) -> bool {
    let mut conditions = rule.conditions.iter();
    conditions.all(|condition| matches_condition(item, condition))
}
