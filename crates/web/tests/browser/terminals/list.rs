//! `terminal-list.test.tsx`, ported.

use crate::support::fixtures::item;
use crate::support::{
    FakeApi, Reply, all, button, click, exists, find, mount, settle, shows_text, text_of, until,
};
use leptos::prelude::*;
use oi_core::items::types::{ItemView, TerminalView};
use oi_web::components::terminal_list::TerminalList;
use oi_web::dom::now_ms;
use serde_json::json;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const HOUR_MS: i64 = 3_600_000;

fn terminal(id: &str, name: &str, is_active: bool, expires_at: Option<i64>) -> ItemView {
    ItemView {
        id: id.to_owned(),
        name: name.to_owned(),
        terminal: Some(TerminalView {
            is_active,
            expires_at,
            is_final_offer: false,
        }),
        ..item()
    }
}

fn active() -> ItemView {
    let expires_at = now_ms() + 72 * HOUR_MS + HOUR_MS / 2;
    terminal("a", "Terminal | Active", true, Some(expires_at))
}

fn sealed() -> ItemView {
    terminal("s", "Terminal | Sealed", false, None)
}

fn stored(item: ItemView) -> ItemView {
    ItemView {
        location_id: "unit-1".to_owned(),
        ..item
    }
}

fn server() -> FakeApi {
    let api = FakeApi::install();
    api.respond("/api/terminals/offer", |_| {
        Reply::json(json!({ "offers": [], "isFinalOffer": false, "currency": "USD" }))
    });
    api
}

fn headings(host: &HtmlElement) -> Vec<String> {
    let headings = all(host, "section > header h2");
    headings.iter().map(|heading| text_of(heading)).collect()
}

#[wasm_bindgen_test]
async fn nothing_renders_without_terminals() {
    let _api = server();
    let host = mount(|| view! { <TerminalList terminals=vec![] /> }).await;
    assert_eq!(text_of(&host), "");
}

#[wasm_bindgen_test]
async fn active_and_sealed_terminals_sit_under_their_own_headings() {
    let _api = server();
    let host = mount(|| view! { <TerminalList terminals=vec![sealed(), active()] /> }).await;
    assert_eq!(headings(&host), ["Active", "Sealed"]);
    assert!(shows_text(&host, "Expires in 3d 0h ("));
}

#[wasm_bindgen_test]
async fn a_sealed_terminal_can_be_activated_unless_it_is_in_a_unit() {
    let _api = server();
    let host = mount(|| view! { <TerminalList terminals=vec![sealed()] /> }).await;
    assert_eq!(headings(&host), ["Sealed"]);
    button(&host, "Activate…");
    let host = mount(|| view! { <TerminalList terminals=vec![stored(sealed())] /> }).await;
    assert!(shows_text(
        &host,
        "In a storage unit. Move it to your inventory to activate it."
    ));
    assert!(!exists(&host, "button"));
}

#[wasm_bindgen_test]
async fn only_an_active_terminal_in_the_inventory_is_asked_for_offers() {
    let api = server();
    let _host =
        mount(|| view! { <TerminalList terminals=vec![stored(active()), sealed()] /> }).await;
    assert!(api.calls().is_empty());
    let _host = mount(|| view! { <TerminalList terminals=vec![active()] /> }).await;
    until(|| !api.calls().is_empty()).await;
    assert_eq!(api.calls().len(), 1);
}

#[wasm_bindgen_test]
async fn new_data_leaves_an_open_confirmation_alone() {
    let _api = server();
    let terminals = RwSignal::new(vec![sealed()]);
    let host = mount(move || view! { <TerminalList terminals=terminals /> }).await;
    click(&button(&host, "Activate…")).await;
    click(&find(&host, "dialog input")).await;
    let priced = ItemView {
        price: Some(99.0),
        name: "Terminal | Renamed".to_owned(),
        ..sealed()
    };
    terminals.set(vec![active(), priced]);
    settle().await;
    let dialog = find(&host, "dialog[open]");
    assert_eq!(
        text_of(&find(&dialog, "h2")),
        "Activate Terminal | Renamed?"
    );
    assert!(!button(&dialog, "Activate permanently").has_attribute("disabled"));
}

#[wasm_bindgen(inline_js = "
    export function take_clock() {
        const [now, set] = [Date.now, window.setInterval];
        let tick;
        Date.now = () => 0;
        window.setInterval = (run) => { tick = run; return 0; };
        return {
            move_to: (time) => { Date.now = () => time; tick(); },
            give_back: () => { Date.now = now; window.setInterval = set; },
        };
    }
    export function move_clock(clock, time) { clock.move_to(time); }
    export function give_back_clock(clock) { clock.give_back(); }
")]
extern "C" {
    fn take_clock() -> wasm_bindgen::JsValue;
    fn move_clock(clock: &wasm_bindgen::JsValue, time: f64);
    fn give_back_clock(clock: &wasm_bindgen::JsValue);
}

#[wasm_bindgen_test]
async fn the_countdown_moves_on_while_the_list_stays_open() {
    let _api = server();
    let clock = take_clock();
    let soon = stored(terminal("e", "Terminal", true, Some(2 * HOUR_MS)));
    let host = mount(move || view! { <TerminalList terminals=vec![soon] /> }).await;
    let before = shows_text(&host, "Expires in 2h (");
    move_clock(&clock, 61.0 * 60_000.0);
    settle().await;
    let after = shows_text(&host, "Expires in less than 1 hour (");
    move_clock(&clock, 2.0 * 3_600_000.0);
    settle().await;
    let expired = shows_text(&host, "Expired");
    give_back_clock(&clock);
    assert!(before);
    assert!(after);
    assert!(expired);
}
