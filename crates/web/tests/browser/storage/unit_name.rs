//! `unit-name.test.tsx`, ported.

use super::samples::renamed;
use crate::support::{
    button, click, exists, find, focused, mount, named, press, shows_text, text_of, type_text,
    until,
};
use leptos::prelude::*;
use oi_web::components::unit_name::{CANCEL_LABEL, EDIT_LABEL, INPUT_LABEL, SAVE_LABEL, UnitName};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlInputElement;

const FIELD: &str = "input";

/// An editor that keeps every name it is asked for.
macro_rules! unit_name {
    ($names:ident) => {
        mount(move || {
            let rename = move |name: String| async move {
                $names.update(|names: &mut Vec<String>| names.push(name));
                Ok(())
            };
            view! { <UnitName name="Unit A" on_rename=rename /> }
        })
        .await
    };
}

#[wasm_bindgen_test]
async fn editing_starts_with_the_name_and_saves_it_trimmed() {
    let names = RwSignal::new(Vec::new());
    let host = unit_name!(names);
    assert!(shows_text(&host, "Unit A"));
    click(&button(&host, EDIT_LABEL)).await;
    let field: HtmlInputElement = named(&host, FIELD, INPUT_LABEL).unchecked_into();
    assert_eq!(field.value(), "Unit A");
    type_text("  Skins  ").await;
    click(&button(&host, SAVE_LABEL)).await;
    until(|| !exists(&host, FIELD)).await;
    assert_eq!(names.get_untracked(), ["Skins"]);
}

#[wasm_bindgen_test]
async fn an_unchanged_or_empty_name_just_closes() {
    let names = RwSignal::new(Vec::new());
    let host = unit_name!(names);
    click(&button(&host, EDIT_LABEL)).await;
    click(&button(&host, SAVE_LABEL)).await;
    assert!(!exists(&host, FIELD));
    click(&button(&host, EDIT_LABEL)).await;
    type_text("").await;
    click(&button(&host, SAVE_LABEL)).await;
    assert!(!exists(&host, FIELD));
    assert!(names.get_untracked().is_empty());
}

#[wasm_bindgen_test]
async fn escape_and_cancel_discard_the_edit() {
    let names = RwSignal::new(Vec::new());
    let host = unit_name!(names);
    click(&button(&host, EDIT_LABEL)).await;
    type_text("Unit Ax").await;
    press("Escape").await;
    assert!(shows_text(&host, "Unit A"));
    click(&button(&host, EDIT_LABEL)).await;
    // The draft is gone, not kept for next time.
    let field: HtmlInputElement = find(&host, FIELD).unchecked_into();
    assert_eq!(field.value(), "Unit A");
    click(&button(&host, CANCEL_LABEL)).await;
    assert!(shows_text(&host, "Unit A"));
    assert!(names.get_untracked().is_empty());
}

#[wasm_bindgen_test]
async fn enter_saves_and_closing_returns_the_focus() {
    for (typed, key, saved) in [
        (None, "Escape", 0),
        (None, "Enter", 0),
        (Some("Unit A2"), "Enter", 1),
    ] {
        let names = RwSignal::new(Vec::new());
        let host = unit_name!(names);
        button(&host, EDIT_LABEL).focus().unwrap();
        press("Enter").await;
        if let Some(typed) = typed {
            type_text(typed).await;
        }
        press(key).await;
        let edit = || {
            let label = focused()?.get_attribute("aria-label")?;
            Some(label == EDIT_LABEL)
        };
        until(|| edit() == Some(true)).await;
        assert_eq!(names.get_untracked().len(), saved, "{typed:?} {key}");
    }
}

#[wasm_bindgen_test]
async fn a_failed_rename_keeps_the_editor_open_with_the_error() {
    let host = mount(|| {
        let fail = |_: String| async { Err("name taken".to_owned()) };
        view! { <UnitName name="Unit A" on_rename=fail /> }
    })
    .await;
    click(&button(&host, EDIT_LABEL)).await;
    type_text("Unit Ab").await;
    click(&button(&host, SAVE_LABEL)).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "name taken");
    assert!(exists(&host, FIELD));
}

#[wasm_bindgen_test]
async fn a_name_that_changes_elsewhere_shows() {
    let name = RwSignal::new("Unit A".to_owned());
    let host = mount(move || view! { <UnitName name=name on_rename=renamed /> }).await;
    name.set("Skins".to_owned());
    crate::support::settle().await;
    assert!(shows_text(&host, "Skins"));
}
