use crate::support::{mount, settle, text_of};
use leptos::prelude::*;
use oi_core::organiser::types::{ConditionKind, OrganiserRule, RuleCondition};
use oi_web::stores::{OrganiserRules, RuleMove, use_organiser_rules};
use std::collections::HashSet;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::Storage;

const SHARED_KEY: &str = "openinventory:organiser-rules";

fn storage() -> Storage {
    window().local_storage().unwrap().unwrap()
}

fn stored(account: &str) -> Option<String> {
    let key = format!("{SHARED_KEY}:{account}");
    storage().get_item(&key).unwrap()
}

fn rule(id: &str) -> OrganiserRule {
    OrganiserRule {
        id: id.to_owned(),
        target_unit_id: "u1".to_owned(),
        conditions: vec![RuleCondition {
            kind: ConditionKind::Category,
            value: "Rifle".to_owned(),
        }],
    }
}

fn rule_json(id: &str) -> String {
    format!(
        r#"{{"id":"{id}","targetUnitId":"u1","conditions":[{{"kind":"category","value":"Rifle"}}]}}"#
    )
}

/// The rules of `account`, whose units are `units`, with their ids as the page's text.
macro_rules! rules_of {
    ($account:expr, $units:expr) => {{
        let handle = StoredValue::new(None::<OrganiserRules>);
        let account = Signal::stored($account.map(str::to_owned));
        let units: HashSet<String> = $units.into_iter().map(str::to_owned).collect();
        let host = mount(move || {
            let rules = use_organiser_rules(account, Signal::stored(units));
            handle.set_value(Some(rules));
            move || {
                let rules = rules.rules.read();
                let ids = rules.iter().map(|rule| rule.id.as_str());
                ids.collect::<Vec<_>>().join(" ")
            }
        })
        .await;
        (host, handle.get_value().unwrap())
    }};
}

#[wasm_bindgen_test]
async fn rules_are_added_moved_and_removed_and_stored_per_account() {
    storage().clear().unwrap();
    let (host, rules) = rules_of!(Some("edits"), ["u1"]);
    for id in ["a", "b", "c"] {
        rules.add(rule(id));
    }
    settle().await;
    assert_eq!(text_of(&host), "a b c");
    rules.shift("c", RuleMove::Earlier);
    settle().await;
    assert_eq!(text_of(&host), "a c b");
    rules.shift("a", RuleMove::Later);
    settle().await;
    assert_eq!(text_of(&host), "c a b");
    // At either end, or for a rule that is gone, there is nowhere to go.
    rules.shift("c", RuleMove::Earlier);
    rules.shift("b", RuleMove::Later);
    rules.shift("x", RuleMove::Later);
    settle().await;
    assert_eq!(text_of(&host), "c a b");
    rules.remove("a");
    settle().await;
    assert_eq!(text_of(&host), "c b");
    assert_eq!(
        stored("edits"),
        Some(format!("[{},{}]", rule_json("c"), rule_json("b")))
    );
    let (other, _) = rules_of!(Some("untouched"), ["u1"]);
    assert_eq!(text_of(&other), "");
}

#[wasm_bindgen_test]
async fn a_fifty_first_rule_is_refused() {
    storage().clear().unwrap();
    let (_host, rules) = rules_of!(Some("many"), ["u1"]);
    for index in 0..51 {
        rules.add(rule(&index.to_string()));
    }
    assert_eq!(rules.rules.read_untracked().len(), 50);
}

#[wasm_bindgen_test]
async fn without_an_account_there_is_nothing_to_edit() {
    storage().clear().unwrap();
    let (host, rules) = rules_of!(None::<&str>, ["u1"]);
    rules.add(rule("a"));
    settle().await;
    assert_eq!(text_of(&host), "");
    assert_eq!(storage().length().unwrap(), 0);
}

#[wasm_bindgen_test]
async fn shared_rules_go_to_the_first_account_that_has_all_their_units() {
    storage().clear().unwrap();
    let shared = format!("[{}]", rule_json("old"));
    storage().set_item(SHARED_KEY, &shared).unwrap();
    let (host, _) = rules_of!(Some("stranger"), ["u2"]);
    assert_eq!(text_of(&host), "");
    assert!(storage().get_item(SHARED_KEY).unwrap().is_some());
    let (host, _) = rules_of!(Some("author"), ["u1", "u2"]);
    assert_eq!(text_of(&host), "old");
    assert_eq!(stored("author"), Some(shared));
    assert_eq!(storage().get_item(SHARED_KEY).unwrap(), None);
}

#[wasm_bindgen_test]
async fn unusable_rules_are_ignored() {
    storage().clear().unwrap();
    let key = format!("{SHARED_KEY}:broken");
    for text in [
        "",
        "{",
        r#"[{"id":"a","targetUnitId":"u1","conditions":[]}]"#,
    ] {
        storage().set_item(&key, text).unwrap();
        let (host, _) = rules_of!(Some("broken"), ["u1"]);
        assert_eq!(text_of(&host), "", "{text}");
    }
}
