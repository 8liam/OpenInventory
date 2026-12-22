//! `tradeup-inputs.test.tsx`, ported.

use super::samples::{GOLDEN, fade, make_item, redline, stat_trak};
use crate::support::{
    Golden, all, button, click, find, focused, mount, settle, shows_text, text_of, type_text,
};
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::ItemView;
use oi_web::components::tradeup_inputs::TradeUpInputs;
use std::collections::HashSet;
use std::sync::Arc;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

fn listed(items: Vec<ItemView>) -> Vec<Arc<ListedItem>> {
    items
        .into_iter()
        .map(ListedItem::new)
        .map(Arc::new)
        .collect()
}

fn candidates() -> Vec<Arc<ListedItem>> {
    listed(vec![
        make_item("a", "AK-47 | Redline"),
        make_item("b", "M4A4 | Howl"),
        stat_trak(),
    ])
}

fn picks(ids: &[&str]) -> Arc<HashSet<String>> {
    Arc::new(ids.iter().map(|&id| id.to_owned()).collect())
}

/// Mounts the inputs with two slots and collects what they report.
macro_rules! mount_inputs {
    ($candidates:expr, $picks:expr, $events:expr) => {{
        let events: RwSignal<Vec<String>> = $events;
        let log = move |event: &str| events.update(|events| events.push(event.to_owned()));
        mount(move || {
            view! {
                <TradeUpInputs
                    candidates=$candidates
                    selected_ids=$picks
                    input_count=2
                    currency="USD"
                    on_toggle=move |id: String| log(&id)
                    on_auto_fill=move |()| log("fill")
                    on_clear=move |()| log("clear")
                />
            }
        })
        .await
    }};
}

fn boxes(host: &HtmlElement) -> Vec<HtmlElement> {
    all(host, "input[type=checkbox]")
}

fn disabled(host: &HtmlElement) -> Vec<bool> {
    let boxes = boxes(host);
    let disabled = boxes.iter().map(|tick| tick.has_attribute("disabled"));
    disabled.collect()
}

#[wasm_bindgen_test]
async fn it_counts_the_filled_slots_and_reports_what_is_pressed() {
    let events = RwSignal::new(Vec::new());
    let host = mount_inputs!(candidates(), picks(&["a"]), events);
    assert_eq!(text_of(&find(&host, "h2")), "Inputs · 1/2");
    click(&button(&host, "Pick cheapest")).await;
    click(&button(&host, "Clear")).await;
    click(&boxes(&host)[1]).await;
    click(&button(
        &host,
        "AK-47 | Redline (Classified) · Click to remove",
    ))
    .await;
    assert_eq!(events.get_untracked(), ["fill", "clear", "b", "a"]);
}

#[wasm_bindgen_test]
async fn a_box_the_page_does_not_tick_stays_empty() {
    let host = mount_inputs!(candidates(), picks(&[]), RwSignal::new(Vec::new()));
    let tick = boxes(&host).remove(0);
    click(&tick).await;
    let tick: web_sys::HtmlInputElement = wasm_bindgen::JsCast::unchecked_into(tick);
    assert!(!tick.checked());
}

#[wasm_bindgen_test]
async fn with_nothing_to_pick_or_clear_both_buttons_are_disabled() {
    let host = mount_inputs!(vec![], picks(&[]), RwSignal::new(Vec::new()));
    assert!(button(&host, "Pick cheapest").has_attribute("disabled"));
    assert!(button(&host, "Clear").has_attribute("disabled"));
}

#[wasm_bindgen_test]
async fn full_slots_and_the_other_kind_of_stat_trak_disable_the_rest() {
    let selected = RwSignal::new(picks(&["a", "b"]));
    let host = mount_inputs!(candidates(), selected, RwSignal::new(Vec::new()));
    assert_eq!(disabled(&host), [false, false, true]);
    selected.set(picks(&["c"]));
    settle().await;
    assert_eq!(disabled(&host), [true, true, false]);
    selected.set(picks(&[]));
    settle().await;
    assert_eq!(disabled(&host), [false, false, false]);
}

#[wasm_bindgen_test]
async fn the_search_box_filters_the_candidates() {
    let host = mount_inputs!(candidates(), picks(&[]), RwSignal::new(Vec::new()));
    click(&find(&host, "input[type=search]")).await;
    type_text(" HOWL").await;
    assert_eq!(boxes(&host).len(), 1);
    // Clearing the search brings the others back in order.
    type_text("").await;
    let names: Vec<_> = all(&host, "ul:last-of-type label")
        .iter()
        .map(|row| text_of(row))
        .collect();
    assert!(names[0].contains("Redline") && names[1].contains("Howl"));
}

#[wasm_bindgen_test]
async fn a_search_that_matches_nothing_renders_as_react_does() {
    let host = mount(|| {
        view! {
            <TradeUpInputs
                candidates=listed(vec![redline(), fade(), stat_trak()])
                selected_ids=picks(&[])
                input_count=3
                currency="USD"
                on_toggle=|_| ()
                on_auto_fill=|()| ()
                on_clear=|()| ()
            />
        }
    })
    .await;
    click(&find(&host, "input[type=search]")).await;
    type_text("zz").await;
    Golden::new(GOLDEN).assert("inputs nothing matches", &host);
}

#[wasm_bindgen_test]
async fn new_prices_leave_the_focused_box_alone() {
    let items = RwSignal::new(candidates());
    let host = mount_inputs!(items, picks(&["a"]), RwSignal::new(Vec::new()));
    let tick = boxes(&host).remove(1);
    tick.focus().unwrap();
    let dearer = ItemView {
        price: Some(77.0),
        ..make_item("b", "M4A4 | Howl")
    };
    items.set(listed(vec![make_item("a", "AK-47 | Redline"), dearer]));
    settle().await;
    assert!(shows_text(&host, "$77.00"));
    assert_eq!(boxes(&host).len(), 2);
    assert_eq!(focused(), Some(tick));
}
