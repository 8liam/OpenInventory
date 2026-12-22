//! `tradeup-summary.test.tsx`, ported.

use super::samples::{GOLDEN, asiimov, fade, howl, odds, redline, stat_trak, unpriced};
use crate::support::{Golden, all, mount, text_of};
use leptos::prelude::*;
use oi_core::items::types::ItemView;
use oi_web::components::tradeup_summary::TradeUpSummary;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
async fn it_renders_as_react_does() {
    let twin = ItemView {
        id: "a2".to_owned(),
        ..redline()
    };
    let inputs = vec![redline(), fade(), twin];
    let host = mount(move || {
        view! { <TradeUpSummary result=odds(vec![howl(), asiimov()]) inputs=inputs /> }
    })
    .await;
    Golden::new(GOLDEN).assert("summary", &host);
    let host = mount(|| {
        view! { <TradeUpSummary result=odds(vec![howl(), unpriced()]) inputs=vec![stat_trak()] /> }
    })
    .await;
    Golden::new(GOLDEN).assert("summary partly priced", &host);
}

#[wasm_bindgen_test]
async fn it_shows_cost_value_best_and_worst() {
    let result = odds(vec![asiimov(), howl()]);
    let host = mount(|| view! { <TradeUpSummary result=result inputs=vec![] /> }).await;
    let figures: Vec<String> = all(&host, "dd")
        .iter()
        .map(|figure| text_of(figure))
        .collect();
    assert_eq!(figures, ["$20.00", "$25.50", "$40.00", "$4.50"]);
}

#[wasm_bindgen_test]
async fn an_unpriced_outcome_leaves_best_and_worst_open() {
    let result = odds(vec![howl(), unpriced()]);
    let host = mount(|| view! { <TradeUpSummary result=result inputs=vec![] /> }).await;
    let dashes = all(&host, "dd")
        .iter()
        .filter(|figure| text_of(figure) == "—")
        .count();
    assert_eq!(dashes, 2);
}
