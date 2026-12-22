//! `tradeup-finder-results.test.tsx`, ported, and the results' DOM against what React rendered.

use super::samples::{GOLDEN, asiimov, fade, howl, odds, redline, stat_trak};
use crate::items::samples::OutOfSight;
use crate::support::{
    FakeApi, Gate, Golden, Reply, all, button, click, exists, find, focused, mount, shows_text,
    text_of, type_text, until,
};
use leptos::prelude::*;
use oi_core::items::tradeup_types::{
    Refusable, TradeUpFinderResponse, TradeUpFinderResult, TradeUpOdds,
};
use oi_core::items::types::ItemView;
use oi_web::client::use_remote_data;
use oi_web::components::tradeup_finder_results::TradeUpFinderResults;
use serde_json::json;
use std::sync::Arc;
use wasm_bindgen_test::wasm_bindgen_test;

const FINDER: &str = "/api/tradeup/find";

fn contracts() -> Vec<TradeUpFinderResult> {
    let dearer = ItemView {
        id: "a2".to_owned(),
        price: Some(13.0),
        ..redline()
    };
    vec![
        TradeUpFinderResult {
            input_ids: ["a", "a2", "b"].map(str::to_owned).to_vec(),
            inputs: vec![redline(), dearer, fade()],
            input_cost: 25.5,
            expected_value: 31.88,
            profit: 6.38,
            odds: Refusable::Ready(odds(vec![howl(), asiimov()])),
        },
        TradeUpFinderResult {
            input_ids: vec!["c".to_owned()],
            inputs: vec![stat_trak()],
            input_cost: 0.0,
            expected_value: -1.0,
            profit: -1.0,
            odds: Refusable::<TradeUpOdds>::Refused {
                reason: "No outcomes".to_owned(),
            },
        },
    ]
}

fn found(results: Vec<TradeUpFinderResult>) -> Reply {
    let response = TradeUpFinderResponse {
        results,
        currency: "USD".to_owned(),
        searched: 100,
    };
    Reply::json(serde_json::to_value(response).unwrap())
}

fn serving(reply: Reply) -> FakeApi {
    let api = FakeApi::install();
    api.respond(FINDER, move |_| reply.clone());
    api
}

macro_rules! mount_results {
    ($on_open:expr, $revision:expr) => {
        mount(move || {
            let path = Signal::stored(Some(FINDER.to_owned()));
            let finder = use_remote_data::<TradeUpFinderResponse>(path, $revision);
            view! { <TradeUpFinderResults finder=finder on_open=$on_open /> }
        })
        .await
    };
    () => {
        mount_results!(|_| (), Signal::stored(1u64))
    };
}

#[wasm_bindgen_test]
async fn it_renders_as_react_does() {
    let _far_away = OutOfSight::new();
    let golden = Golden::new(GOLDEN);
    let _api = serving(found(Vec::new()).after(&Gate::new()));
    let host = mount_results!();
    golden.assert("finder loading", &host);
    assert_eq!(
        find(&host, "[role=status]")
            .get_attribute("aria-busy")
            .as_deref(),
        Some("true")
    );
    let _api = serving(found(Vec::new()));
    let host = mount_results!();
    until(|| shows_text(&host, "No contracts found")).await;
    golden.assert("finder empty", &host);
    let _api = serving(found(contracts()));
    let host = mount_results!();
    until(|| exists(&host, "table")).await;
    golden.assert("finder results", &host);
    click(&find(&host, "tbody button")).await;
    golden.assert("finder contract open", &host);
}

#[wasm_bindgen_test]
async fn an_error_shows_the_message_and_retries() {
    let api = serving(Reply::status(400, json!({ "error": "boom" })));
    let host = mount_results!();
    until(|| shows_text(&host, "boom")).await;
    Golden::new(GOLDEN).assert("finder failed", &host);
    api.respond(FINDER, |_| found(contracts()));
    click(&button(&host, "Try again")).await;
    until(|| exists(&host, "table")).await;
    assert_eq!(api.calls().len(), 2);
}

#[wasm_bindgen_test]
async fn a_contract_opens_and_closes_by_its_row_and_its_button() {
    let _api = serving(found(contracts()));
    let host = mount_results!();
    until(|| exists(&host, "table")).await;
    let toggle = button(&host, "Contract #1");
    let open = || toggle.get_attribute("aria-expanded").unwrap() == "true";
    assert!(!open());
    click(&toggle).await;
    assert!(open());
    assert!(!find(&host, "#contract-0").has_attribute("hidden"));
    assert!(find(&host, "#contract-1").has_attribute("hidden"));
    click(&find(&host, "tbody tr")).await;
    assert!(!open());
}

#[wasm_bindgen_test]
async fn open_in_trade_up_passes_the_contract_back() {
    let opened = RwSignal::new(None::<Arc<TradeUpFinderResult>>);
    let _api = serving(found(contracts()));
    let host = mount_results!(
        move |contract| opened.set(Some(contract)),
        Signal::stored(1u64)
    );
    until(|| exists(&host, "table")).await;
    click(&button(&host, "Contract #1")).await;
    click(&find(&host, "#contract-0 button")).await;
    assert_eq!(*opened.get_untracked().unwrap(), contracts()[0]);
}

#[wasm_bindgen_test]
async fn the_search_box_narrows_the_contracts_by_input_and_outcome() {
    let _api = serving(found(contracts()));
    let host = mount_results!();
    until(|| exists(&host, "table")).await;
    let matches = async |query: &str| {
        click(&find(&host, "input[type=search]")).await;
        type_text(query).await;
        let toggles = all(&host, "tbody button[aria-expanded]");
        toggles
            .iter()
            .map(|toggle| text_of(toggle))
            .collect::<Vec<_>>()
    };
    // An input of the second, and an outcome of the first.
    assert_eq!(matches("asiimov").await, ["Contract #1", "Contract #2"]);
    assert_eq!(matches(" GLOCK ").await, ["Contract #1"]);
    assert_eq!(matches("howl").await, ["Contract #1"]);
    assert_eq!(matches("zz").await, Vec::<String>::new());
    assert!(shows_text(&host, "No items match"));
}

#[wasm_bindgen_test]
async fn a_refetch_keeps_contracts_open_and_focus_in_place() {
    let api = serving(found(contracts()));
    let revision = RwSignal::new(1u64);
    let host = mount_results!(|_| (), revision);
    until(|| exists(&host, "table")).await;
    let toggle = button(&host, "Contract #2");
    toggle.focus().unwrap();
    click(&toggle).await;
    // The second contract is now the best one, and costs something.
    let mut better = contracts();
    better.reverse();
    better[0].input_cost = 4.0;
    api.respond(FINDER, move |_| found(better.clone()));
    revision.set(2);
    until(|| shows_text(&host, "$4.00")).await;
    assert_eq!(text_of(&toggle), "Contract #1");
    assert_eq!(
        toggle.get_attribute("aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(focused(), Some(toggle));
    assert!(!find(&host, "#contract-0").has_attribute("hidden"));
}
