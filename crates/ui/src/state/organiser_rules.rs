use crate::platform::host;
use gpui::App;
use oi_core::organiser::config::ORGANISER_STORAGE_KEY;
use oi_core::organiser::rules::{StoredRules, load_rules, rules_storage_key};
use oi_core::organiser::types::OrganiserRule;
use std::collections::HashSet;

/// The rules an account's storage units are sorted by. `unit_ids` are its units.
pub fn read_rules(account_id: &str, unit_ids: &HashSet<&str>, cx: &App) -> Vec<OrganiserRule> {
    let host = host(cx);
    let own = host.read_stored(&rules_storage_key(account_id));
    let shared = host.read_stored(ORGANISER_STORAGE_KEY);
    let StoredRules { rules, adopted } = load_rules(own.as_deref(), shared.as_deref(), unit_ids);
    if adopted && write_rules(account_id, &rules, cx) {
        host.remove_stored(ORGANISER_STORAGE_KEY);
    }
    rules
}

/// Returns whether there was something to store.
pub fn write_rules(account_id: &str, rules: &[OrganiserRule], cx: &App) -> bool {
    match serde_json::to_string(rules) {
        Ok(stored) => {
            host(cx).write_stored(&rules_storage_key(account_id), &stored);
            true
        }
        Err(error) => {
            tracing::error!(%error, "the organiser rules were not stored");
            false
        }
    }
}
