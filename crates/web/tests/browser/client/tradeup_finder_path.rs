//! `tradeup-finder-path.test.tsx`, as far as it is about loading: contracts found under another
//! StatTrak filter must not stay open-able while the new ones load, not even from the cache.

use super::Probe;
use crate::support::{FakeApi, Gate, Reply, find, mount, settle, text_of, until};
use oi_web::client::PreviousPath;
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;

const ALL: &str = "/api/tradeup/find?rarity=rarity_rare_weapon&statTrak=all&account=7";
const STAT_TRAK: &str = "/api/tradeup/find?rarity=rarity_rare_weapon&statTrak=stattrak&account=7";

#[wasm_bindgen_test]
async fn changing_the_stat_trak_filter_hides_the_old_contracts_until_new_ones_arrive() {
    let api = FakeApi::install();
    api.respond(ALL, |_| Reply::json(json!("contracts")));
    let gate = Gate::new();
    let held = gate.clone();
    api.respond(STAT_TRAK, move |_| {
        Reply::json(json!("StatTrak contracts")).after(&held)
    });
    let probe = Probe::at(ALL);
    let host = mount(move || probe.view(PreviousPath::Discard)).await;
    let shown = || text_of(&find(&host, "p"));
    until(|| shown() == "contracts").await;
    probe.go_to(STAT_TRAK);
    settle().await;
    assert_eq!(shown(), "loading");
    until(|| api.calls().len() == 2).await;
    gate.open().await;
    assert_eq!(shown(), "StatTrak contracts");
    // Back to the first filter: its contracts were not kept, so they are searched again.
    api.respond(ALL, |_| Reply::json(json!("contracts")).after(&Gate::new()));
    probe.go_to(ALL);
    settle().await;
    assert_eq!(shown(), "loading");
}
