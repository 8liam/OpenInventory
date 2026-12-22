//! `plan-preview.test.tsx`, ported.

use super::samples::{condition, item_in, plan, unit};
use crate::support::{exists, mount, named, shows_text};
use leptos::prelude::*;
use oi_core::items::types::ItemView;
use oi_core::organiser::types::{ConditionKind, OrganiserRule};
use oi_web::components::plan_preview::PlanPreview;
use oi_web::components::plan_preview::config::{
    HEADING, NO_MATCHES, NO_RULES, NOTHING_TO_MOVE, step, unit_line,
};
use wasm_bindgen_test::wasm_bindgen_test;

fn rule(target: &str) -> OrganiserRule {
    OrganiserRule {
        id: "r1".to_owned(),
        target_unit_id: target.to_owned(),
        conditions: vec![condition(ConditionKind::Category, "Rifle")],
    }
}

macro_rules! preview {
    ($items:expr, $rules:expr) => {{
        let rules: Vec<OrganiserRule> = $rules;
        let plan = plan(&$items, &[unit("u1", "Unit A", 0)], &rules);
        mount(move || view! { <PlanPreview plan=plan rules=rules /> }).await
    }};
}

#[wasm_bindgen_test]
async fn with_no_rules_it_asks_for_one() {
    let host = preview!([], vec![]);
    named(&host, "section", HEADING);
    assert!(shows_text(&host, NO_RULES));
}

#[wasm_bindgen_test]
async fn a_match_shows_the_move_and_the_units_new_count() {
    let host = preview!([item_in("a", "inventory")], vec![rule("u1")]);
    assert!(shows_text(&host, &step(1, "Inventory", "Unit A")));
    assert!(shows_text(&host, &unit_line("Unit A", 0, 1, 1000)));
    assert!(!exists(&host, "[role=alert]"));
}

#[wasm_bindgen_test]
async fn nothing_to_move_says_why() {
    let pistol = ItemView {
        category: "Pistol".to_owned(),
        ..item_in("a", "inventory")
    };
    let host = preview!([pistol], vec![rule("u1")]);
    assert!(shows_text(&host, NO_MATCHES));
    let host = preview!([item_in("a", "u1")], vec![rule("u1")]);
    assert!(shows_text(&host, NOTHING_TO_MOVE));
}

#[wasm_bindgen_test]
async fn a_rule_for_a_missing_unit_is_a_problem() {
    let host = preview!([item_in("a", "inventory")], vec![rule("gone")]);
    assert!(exists(&host, "[role=alert]"));
}
