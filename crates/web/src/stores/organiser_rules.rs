use crate::dom::{read_stored, remove_stored, write_stored};
use leptos::prelude::*;
use oi_core::organiser::config::{MAX_RULES, ORGANISER_STORAGE_KEY, ORGANISER_STORAGE_SEPARATOR};
use oi_core::organiser::types::OrganiserRule;
use oi_core::organiser::validate::parse_rules;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// Rules edited this session, by SteamID; accounts not here are read from storage on demand.
static EDITED: LazyLock<ArcRwSignal<HashMap<String, Vec<OrganiserRule>>>> =
    LazyLock::new(|| ArcRwSignal::new(HashMap::new()));

/// Which way a rule moves in the list. Rules are tried in order, so position is meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleMove {
    Earlier,
    Later,
}

/// One account's organiser rules and the edits on them.
#[derive(Clone, Copy)]
pub struct OrganiserRules {
    pub rules: Memo<Vec<OrganiserRule>>,
    account_id: Signal<Option<String>>,
}

/// The rules of `account_id`; empty and inert without an account.
pub fn use_organiser_rules(
    account_id: Signal<Option<String>>,
    unit_ids: Signal<HashSet<String>>,
) -> OrganiserRules {
    let rules = Memo::new(move |_| {
        let Some(account_id) = account_id.get() else {
            return Vec::new();
        };
        let edited = EDITED.with(|edited| edited.get(&account_id).cloned());
        edited.unwrap_or_else(|| load_rules(&account_id, &unit_ids.read()))
    });
    OrganiserRules { rules, account_id }
}

impl OrganiserRules {
    pub fn add(self, rule: OrganiserRule) {
        self.update(|rules| {
            let room = rules.len() < MAX_RULES;
            if room {
                rules.push(rule);
            }
            room
        });
    }

    pub fn remove(self, id: &str) {
        self.update(|rules| {
            rules.retain(|rule| rule.id != id);
            true
        });
    }

    pub fn shift(self, id: &str, to: RuleMove) {
        self.update(|rules| {
            let Some(from) = rules.iter().position(|rule| rule.id == id) else {
                return false;
            };
            let to = match to {
                RuleMove::Earlier => from.checked_sub(1),
                RuleMove::Later => Some(from + 1).filter(|to| *to < rules.len()),
            };
            to.is_some_and(|to| {
                rules.swap(from, to);
                true
            })
        });
    }

    /// Saves what `change` made of the rules, unless it says there is nothing to save.
    fn update(self, change: impl FnOnce(&mut Vec<OrganiserRule>) -> bool) {
        let Some(account_id) = self.account_id.get_untracked() else {
            return;
        };
        let mut rules = self.rules.get_untracked();
        if change(&mut rules) {
            persist(&account_id, &rules);
            EDITED.update(|edited| {
                edited.insert(account_id, rules);
            });
        }
    }
}

fn storage_key(account_id: &str) -> String {
    format!("{ORGANISER_STORAGE_KEY}{ORGANISER_STORAGE_SEPARATOR}{account_id}")
}

fn read_rules(key: &str) -> Option<Vec<OrganiserRule>> {
    parse_rules(serde_json::from_str(&read_stored(key)?).ok()?).ok()
}

fn persist(account_id: &str, rules: &[OrganiserRule]) {
    if let Ok(rules) = serde_json::to_string(rules) {
        write_stored(&storage_key(account_id), &rules);
    }
}

/// The account's saved rules. Rules saved before they were per account are adopted by the first
/// account whose units they all target, since only that account can have written them.
fn load_rules(account_id: &str, unit_ids: &HashSet<String>) -> Vec<OrganiserRule> {
    if let Some(own) = read_rules(&storage_key(account_id)) {
        return own;
    }
    let legacy = read_rules(ORGANISER_STORAGE_KEY).unwrap_or_default();
    let targets_own_units = legacy
        .iter()
        .all(|rule| unit_ids.contains(&rule.target_unit_id));
    if legacy.is_empty() || !targets_own_units {
        return Vec::new();
    }
    persist(account_id, &legacy);
    remove_stored(ORGANISER_STORAGE_KEY);
    legacy
}
