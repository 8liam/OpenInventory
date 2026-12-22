//! `organiser-rule-form.test.tsx`, ported.

use super::samples::{condition, unit};
use crate::support::{all, button, click, find, mount, named, shows_text, text_of, type_text};
use leptos::prelude::*;
use oi_core::organiser::config::MAX_CONDITIONS_PER_RULE;
use oi_core::organiser::types::{ConditionKind, OrganiserRule};
use oi_web::components::organiser_rule_form::config::{
    ADD_CONDITION, ADD_RULE, HEADING, INVALID, REMOVE_CONDITION, TARGET_LABEL, VALUE_LABEL,
};
use oi_web::components::organiser_rule_form::{OrganiserRuleForm, Suggestions};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlButtonElement, HtmlElement, HtmlInputElement};

macro_rules! form {
    ($added:ident) => {
        mount(move || {
            let units = vec![unit("u1", "Unit A", 0), unit("u2", "Unit B", 0)];
            let add = move |rule| $added.update(|rules: &mut Vec<OrganiserRule>| rules.push(rule));
            view! { <OrganiserRuleForm units=units suggestions=Suggestions::default() on_add=add /> }
        })
        .await
    };
}

fn values(host: &HtmlElement) -> Vec<HtmlElement> {
    all(host, &format!("input[aria-label='{VALUE_LABEL}']"))
}

/// Fills in the last condition and the unit, and adds the rule.
pub async fn add_rule(host: &HtmlElement, value: &str, target: &str) {
    values(host).last().unwrap().focus().unwrap();
    type_text(value).await;
    click(&named(host, "[role=combobox]", TARGET_LABEL)).await;
    let options = all(host, "[role=option]");
    let unit = options.iter().find(|option| shows_text(option, target));
    click(unit.unwrap()).await;
    click(&button(host, ADD_RULE)).await;
}

#[wasm_bindgen_test]
async fn a_labelled_form_with_one_blank_condition_refuses_to_be_incomplete() {
    let added = RwSignal::new(Vec::new());
    let host = form!(added);
    named(&host, "form", HEADING);
    assert_eq!(values(&host).len(), 1);
    click(&button(&host, ADD_RULE)).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), INVALID);
    assert!(added.get_untracked().is_empty());
}

#[wasm_bindgen_test]
async fn a_complete_rule_is_added_trimmed_and_the_form_starts_over() {
    let added = RwSignal::new(Vec::new());
    let host = form!(added);
    add_rule(&host, "  Rifle ", "Unit B").await;
    let rules = added.get_untracked();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].target_unit_id, "u2");
    assert_eq!(
        rules[0].conditions,
        [condition(ConditionKind::Category, "Rifle")]
    );
    let field: HtmlInputElement = values(&host).remove(0).unchecked_into();
    assert_eq!(field.value(), "");
    add_rule(&host, "Knife", "Unit A").await;
    let rules = added.get_untracked();
    assert_ne!(rules[0].id, rules[1].id);
}

#[wasm_bindgen_test]
async fn conditions_are_added_up_to_the_limit_and_removed() {
    let added = RwSignal::new(Vec::new());
    let host = form!(added);
    values(&host)[0].focus().unwrap();
    type_text("first").await;
    for _ in 1..MAX_CONDITIONS_PER_RULE {
        click(&button(&host, ADD_CONDITION)).await;
    }
    assert_eq!(values(&host).len(), MAX_CONDITIONS_PER_RULE);
    let add: HtmlButtonElement = button(&host, ADD_CONDITION).unchecked_into();
    assert!(add.disabled());
    click(&button(&host, REMOVE_CONDITION)).await;
    let left = values(&host);
    assert_eq!(left.len(), MAX_CONDITIONS_PER_RULE - 1);
    let field: HtmlInputElement = left[0].clone().unchecked_into();
    assert_eq!(field.value(), "");
    assert!(!add.disabled());
}
