//! An account's saved rules: what is stored, and the edits on them (the pure part of
//! `organiser.store.ts`).

use std::collections::HashSet;

use super::config::{MAX_RULES, ORGANISER_STORAGE_KEY, ORGANISER_STORAGE_SEPARATOR};
use super::types::OrganiserRule;
use super::validate::parse_rules;
use crate::utils::string_enum;

/// Where one account's rules are stored. Rules saved before they were per account are under
/// [`ORGANISER_STORAGE_KEY`] itself.
pub fn rules_storage_key(account_id: &str) -> String {
    format!("{ORGANISER_STORAGE_KEY}{ORGANISER_STORAGE_SEPARATOR}{account_id}")
}

/// Rules read from storage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredRules {
    pub rules: Vec<OrganiserRule>,
    /// The rules came from the shared key: save them under the account's own key and remove it.
    pub adopted: bool,
}

fn parse_stored(raw: Option<&str>) -> Option<Vec<OrganiserRule>> {
    parse_rules(serde_json::from_str(raw?).ok()?).ok()
}

/// The account's saved rules. Rules saved before they were per account are adopted by the first
/// account whose units they all target, since only that account can have written them.
pub fn load_rules(
    own: Option<&str>,
    shared: Option<&str>,
    unit_ids: &HashSet<&str>,
) -> StoredRules {
    if let Some(rules) = parse_stored(own) {
        return StoredRules {
            rules,
            adopted: false,
        };
    }
    parse_stored(shared)
        .filter(|rules| {
            let mut targets = rules.iter().map(|rule| rule.target_unit_id.as_str());
            !rules.is_empty() && targets.all(|unit| unit_ids.contains(unit))
        })
        .map(|rules| StoredRules {
            rules,
            adopted: true,
        })
        .unwrap_or_default()
}

string_enum! {
    /// Rules are tried in order, so position is meaning.
    pub enum RuleMove {
        Earlier = "earlier",
        Later = "later",
    }
}

/// The rules with one more at the end, or `None` when the list is full.
pub fn add_rule(rules: &[OrganiserRule], rule: OrganiserRule) -> Option<Vec<OrganiserRule>> {
    (rules.len() < MAX_RULES).then(|| rules.iter().cloned().chain([rule]).collect())
}

pub fn remove_rule(rules: &[OrganiserRule], id: &str) -> Vec<OrganiserRule> {
    rules.iter().filter(|rule| rule.id != id).cloned().collect()
}

/// The rules with one swapped with its neighbour, or `None` when it can't move that way.
pub fn move_rule(
    rules: &[OrganiserRule],
    id: &str,
    direction: RuleMove,
) -> Option<Vec<OrganiserRule>> {
    let from = rules.iter().position(|rule| rule.id == id)?;
    let to = match direction {
        RuleMove::Earlier => from.checked_sub(1)?,
        RuleMove::Later => from + 1,
    };
    let mut next = rules.to_vec();
    if to >= next.len() {
        return None;
    }
    next.swap(from, to);
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organiser::types::{ConditionKind, RuleCondition};

    fn rule(id: &str, unit: &str) -> OrganiserRule {
        OrganiserRule {
            id: id.to_owned(),
            target_unit_id: unit.to_owned(),
            conditions: vec![RuleCondition {
                kind: ConditionKind::Name,
                value: "case".to_owned(),
            }],
        }
    }

    fn stored(rules: &[OrganiserRule]) -> String {
        serde_json::to_string(rules).unwrap()
    }

    fn order(rules: Option<Vec<OrganiserRule>>) -> Option<String> {
        rules.map(|rules| rules.into_iter().map(|rule| rule.id).collect())
    }

    #[test]
    fn rules_are_stored_per_account_in_the_typescript_shape() {
        assert_eq!(rules_storage_key("7"), "openinventory:organiser-rules:7");
        assert_eq!(
            stored(&[rule("r", "u")]),
            r#"[{"id":"r","targetUnitId":"u","conditions":[{"kind":"name","value":"case"}]}]"#
        );
    }

    #[test]
    fn own_rules_win_even_when_empty() {
        let shared = stored(&[rule("old", "u")]);
        let units = HashSet::from(["u"]);
        let own = stored(&[rule("own", "gone")]);
        let loaded = load_rules(Some(&own), Some(&shared), &units);
        assert_eq!(loaded.rules, [rule("own", "gone")]);
        assert!(!loaded.adopted);
        assert_eq!(
            load_rules(Some("[]"), Some(&shared), &units),
            StoredRules::default()
        );
    }

    #[test]
    fn shared_rules_are_adopted_only_by_the_account_that_has_every_target() {
        let shared = stored(&[rule("a", "u1"), rule("b", "u2")]);
        let owner = load_rules(Some("{broken"), Some(&shared), &HashSet::from(["u1", "u2"]));
        assert_eq!(owner.rules.len(), 2);
        assert!(owner.adopted);
        let other = load_rules(None, Some(&shared), &HashSet::from(["u1"]));
        assert_eq!(other, StoredRules::default());
        let empty = load_rules(None, Some("[]"), &HashSet::new());
        assert!(!empty.adopted, "an empty list is nobody's");
    }

    #[test]
    fn rules_move_one_place_and_stop_at_the_ends() {
        let rules = [rule("a", "u"), rule("b", "u"), rule("c", "u")];
        let moved = |id, direction| order(move_rule(&rules, id, direction));
        assert_eq!(moved("b", RuleMove::Earlier).as_deref(), Some("bac"));
        assert_eq!(moved("b", RuleMove::Later).as_deref(), Some("acb"));
        assert_eq!(moved("a", RuleMove::Earlier), None);
        assert_eq!(moved("c", RuleMove::Later), None);
        assert_eq!(moved("missing", RuleMove::Later), None);
    }

    #[test]
    fn rules_are_added_up_to_the_limit_and_removed_by_id() {
        let one_left = vec![rule("a", "u"); MAX_RULES - 1];
        let full = add_rule(&one_left, rule("z", "u")).unwrap();
        assert_eq!(full.last(), Some(&rule("z", "u")));
        assert_eq!(add_rule(&full, rule("over", "u")), None);
        assert_eq!(remove_rule(&full, "a"), [rule("z", "u")]);
    }
}
