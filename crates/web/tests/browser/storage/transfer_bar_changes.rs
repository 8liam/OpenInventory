//! `transfer-bar.test.tsx`, ported: what changes under a move that is being set up.

use super::samples::{item_in, list, unit};
use super::transfer_bar::{ask_to_move, can_move, from_inventory, picker, units};
use crate::support::{FakeApi, all, exists, mount, settle, shows_text};
use leptos::prelude::*;
use oi_web::components::transfer_bar::TransferBar;
use oi_web::components::transfer_bar::config::{CHOOSE, CONFIRM_BUTTON};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

fn is_confirming(host: &HtmlElement) -> bool {
    let buttons = all(host, "button");
    buttons
        .iter()
        .any(|button| shows_text(button, CONFIRM_BUTTON))
}

#[wasm_bindgen_test]
async fn a_selection_from_another_place_starts_the_move_over() {
    let _api = FakeApi::install();
    let selected = RwSignal::new(from_inventory());
    let host = mount(move || {
        view! { <TransferBar selected=selected units=units() busy=false on_clear=|()| () /> }
    })
    .await;
    ask_to_move(&host, "Unit A").await;
    assert!(is_confirming(&host));
    let in_unit = || item_in("i2", "u1");
    selected.set(list([item_in("i1", "inventory"), in_unit()]));
    settle().await;
    assert!(!is_confirming(&host));
    assert!(exists(&host, "[role=combobox]"));
    selected.set(list([in_unit()]));
    settle().await;
    assert!(shows_text(&picker(&host), CHOOSE));
}

#[wasm_bindgen_test]
async fn a_destination_that_fills_up_returns_to_the_picker() {
    let _api = FakeApi::install();
    let units = RwSignal::new(vec![unit("u1", "Unit A", 10)]);
    let host = mount(move || {
        view! { <TransferBar selected=from_inventory() units=units busy=false on_clear=|()| () /> }
    })
    .await;
    ask_to_move(&host, "Unit A").await;
    // One more item in the unit changes nothing for this move.
    units.set(vec![unit("u1", "Unit A", 11)]);
    settle().await;
    assert!(is_confirming(&host));
    units.set(vec![unit("u1", "Unit A", 1000)]);
    settle().await;
    assert!(!is_confirming(&host));
    assert!(!can_move(&host));
}
