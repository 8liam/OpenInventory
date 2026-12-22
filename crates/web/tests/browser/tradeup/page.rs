//! What ties the trade-up page together: its two views, the picks, and `tradeup-finder-path.test.tsx`.

use crate::sample_pages::{BROKEN, open_page, sample, server};
use crate::support::{
    FakeApi, Gate, Reply, all, button, click, exists, find, maybe, named, settle, shows_text,
    text_of, until,
};
use leptos::prelude::*;
use oi_web::components::tradeup_finder_controls::STAT_TRAK_LABEL;
use oi_web::routes::TradeUpPage;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const CANDIDATES: &str = "/api/tradeup";
const FINDER: &str = "/api/tradeup/find";
const ODDS: &str = "/api/tradeup/odds";

fn full() -> FakeApi {
    server(&[
        (CANDIDATES, "candidates"),
        (FINDER, "contracts"),
        (ODDS, "odds"),
    ])
}

macro_rules! open_trade_up {
    ($api:expr, $url:expr) => {{
        let host = open_page($api, $url, || view! { <TradeUpPage /> }).await;
        until(|| !exists(&host, "[aria-busy]")).await;
        host
    }};
}

/// The names in the slots, in order.
fn slots(host: &HtmlElement) -> Vec<String> {
    let slots = all(host, "button[title$='Click to remove'] > span:last-child");
    slots.iter().map(|slot| text_of(slot)).collect()
}

fn last_ids(api: &FakeApi) -> Option<String> {
    let path = api.calls_to(ODDS).last()?.path.clone();
    let (_, rest) = path.split_once("ids=")?;
    rest.split('&').next().map(str::to_owned)
}

fn shown_view(host: &HtmlElement) -> &'static str {
    let views = all(host, "[role=region] > div");
    match (
        views[0].has_attribute("hidden"),
        views[1].has_attribute("hidden"),
    ) {
        (true, false) => "tradeup",
        (false, true) => "finder",
        _ => "both or neither",
    }
}

#[wasm_bindgen_test]
async fn the_address_says_which_view_is_open() {
    let api = full();
    let host = open_trade_up!(&api, "/tradeup?view=finder");
    assert_eq!(shown_view(&host), "finder");
    let history = window().history().unwrap();
    let before = history.length().unwrap();
    // The view already open adds no step to the back button.
    click(&button(&host, "EV finder")).await;
    assert_eq!(history.length().unwrap(), before);
    click(&button(&host, "Trade-up")).await;
    assert_eq!(shown_view(&host), "tradeup");
    assert_eq!(window().location().search().unwrap(), "?view=tradeup");
}

#[wasm_bindgen_test]
async fn picks_are_asked_about_in_the_order_they_were_made() {
    let api = full();
    let host = open_trade_up!(&api, "/tradeup");
    assert!(api.calls_to(ODDS).is_empty());
    let boxes = all(&host, "li input[type=checkbox]");
    click(&boxes[1]).await;
    click(&boxes[0]).await;
    until(|| last_ids(&api).as_deref() == Some("b,a")).await;
    assert_eq!(slots(&host), ["AK-47 | Redline", "M4A4 | Howl"]);
    until(|| shows_text(&host, "Select 2 more skins")).await;
    // Unticking one takes it out.
    click(&boxes[1]).await;
    until(|| last_ids(&api).as_deref() == Some("a")).await;
    assert_eq!(slots(&host), ["AK-47 | Redline"]);
    click(&button(&host, "Clear")).await;
    assert!(slots(&host).is_empty());
    assert!(shows_text(&host, "Pick skins above to see"));
}

#[wasm_bindgen_test]
async fn pick_cheapest_never_mixes_stat_trak() {
    let api = full();
    let host = open_trade_up!(&api, "/tradeup");
    click(&button(&host, "Pick cheapest")).await;
    until(|| last_ids(&api).as_deref() == Some("a,b")).await;
}

#[wasm_bindgen_test]
async fn a_contract_opens_in_the_calculator() {
    let api = full();
    let host = open_trade_up!(&api, "/tradeup?view=finder");
    click(&button(&host, "Contract #1")).await;
    click(&find(&host, "#contract-0 button")).await;
    assert_eq!(shown_view(&host), "tradeup");
    assert_eq!(slots(&host), ["AK-47 | Redline", "M4A4 | Howl"]);
    until(|| last_ids(&api).as_deref() == Some("a,b")).await;
}

#[wasm_bindgen_test]
async fn another_rarity_forgets_the_picks_and_waits_for_its_own_candidates() {
    let api = full();
    let host = open_trade_up!(&api, "/tradeup");
    click(&find(&host, "li input")).await;
    let gate = Gate::new();
    let held = gate.clone();
    api.respond("/api/tradeup?rarity=rarity_ancient_weapon", move |_| {
        let mut covert = sample("candidates");
        covert["rarityId"] = "rarity_ancient_weapon".into();
        Reply::json(covert).after(&held)
    });
    let covert = all(&host, "[role=radio]").pop().unwrap();
    click(&covert).await;
    until(|| api.calls_to("/api/tradeup?rarity=rarity_ancient").len() == 1).await;
    // The last rarity's skins are not offered under this one.
    assert!(!exists(&host, "li input"));
    assert!(exists(&host, "[aria-busy]"));
    gate.open().await;
    until(|| exists(&host, "li input")).await;
    assert!(slots(&host).is_empty());
}

#[wasm_bindgen_test]
async fn changing_the_stat_trak_filter_hides_the_old_contracts_until_new_ones_arrive() {
    let api = full();
    let host = open_trade_up!(&api, "/tradeup?view=finder");
    button(&host, "Contract #1");
    api.respond(FINDER, |_| {
        Reply::json(sample("contracts")).after(&Gate::new())
    });
    click(&named(&host, "[role=combobox]", STAT_TRAK_LABEL)).await;
    click(&named(&host, "[role=option]", "StatTrak only")).await;
    settle().await;
    assert!(
        maybe(&host, "tbody button").is_none(),
        "old contracts still listed"
    );
}

#[wasm_bindgen_test]
async fn a_failed_page_can_be_tried_again() {
    let api = server(&[(CANDIDATES, BROKEN), (FINDER, "noContracts")]);
    let host = open_trade_up!(&api, "/tradeup");
    api.respond("/api/tradeup?", |_| Reply::json(sample("candidates")));
    let again = button(&host, "Try again");
    click(&again).await;
    until(|| exists(&host, "li input")).await;
}
