//! The cases of `tools/goldens/tradeup.cases.tsx` that need no steps of their own, and the page.

use super::samples::{GOLDEN, asiimov, fade, howl, redline, stat_trak, unpriced};
use crate::items::samples::OutOfSight;
use crate::sample_pages::{BROKEN, NEVER, becomes, open_page, server};
use crate::support::{Golden, click, exists, find, mount, until};
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::tradeup_types::TradeUpOutcome;
use oi_web::components::tradeup_inputs::TradeUpInputs;
use oi_web::components::tradeup_item_tile::TradeUpItemTile;
use oi_web::components::tradeup_outcomes::TradeUpOutcomes;
use oi_web::components::tradeup_skeleton::TradeUpSkeleton;
use oi_web::routes::TradeUpPage;
use std::collections::HashSet;
use std::sync::Arc;
use wasm_bindgen_test::wasm_bindgen_test;

const CANDIDATES: &str = "/api/tradeup";
const FINDER: &str = "/api/tradeup/find";
const ODDS: &str = "/api/tradeup/odds";

macro_rules! same_dom {
    ($name:literal, $($view:tt)*) => {{
        let host = mount(move || view! { $($view)* }).await;
        Golden::new(GOLDEN).assert($name, &host);
    }};
}

fn tile(item: TradeUpOutcome, currency: &str, input_cost: f64) -> impl IntoView {
    view! {
        <TradeUpItemTile
            name=item.name
            image_url=item.image_url
            rarity_color=item.rarity_color
            price=item.price
            currency=currency
            probability=item.probability
            input_cost=input_cost
        />
    }
}

#[wasm_bindgen_test]
async fn tiles() {
    let _far_away = OutOfSight::new();
    let item = howl();
    same_dom!(
        "tile of an input",
        <TradeUpItemTile
            name=item.name
            image_url=item.image_url
            rarity_color=item.rarity_color
            price=item.price
            currency="USD"
            count=3
        />
    );
    same_dom!("tile of a gain", { tile(howl(), "USD", 20.0) });
    same_dom!("tile of a loss", { tile(asiimov(), "EUR", 20.0) });
    same_dom!("tile without a price", { tile(unpriced(), "USD", 20.0) });
}

#[wasm_bindgen_test]
async fn outcomes_and_skeleton() {
    let _far_away = OutOfSight::new();
    same_dom!(
        "outcomes",
        <TradeUpOutcomes outcomes=vec![howl(), asiimov(), unpriced()] input_cost=20.0 currency="USD" />
    );
    same_dom!("outcomes empty", <TradeUpOutcomes outcomes=vec![] input_cost=0.0 currency="USD" />);
    same_dom!("skeleton", <TradeUpSkeleton />);
}

#[wasm_bindgen_test]
async fn inputs() {
    let _far_away = OutOfSight::new();
    let golden = Golden::new(GOLDEN);
    let all = || vec![redline(), fade(), stat_trak()];
    for (name, items, picks, input_count) in [
        ("inputs without picks", all(), vec![], 3),
        ("inputs with one pick", all(), vec!["a"], 3),
        ("inputs full", all(), vec!["a", "b"], 2),
        ("inputs without candidates", vec![], vec![], 3),
    ] {
        let items: Vec<_> = items
            .into_iter()
            .map(ListedItem::new)
            .map(Arc::new)
            .collect();
        let picks: HashSet<String> = picks.into_iter().map(str::to_owned).collect();
        let host = mount(move || {
            view! {
                <TradeUpInputs
                    candidates=items
                    selected_ids=Arc::new(picks)
                    input_count=input_count
                    currency="USD"
                    on_toggle=|_| ()
                    on_auto_fill=|()| ()
                    on_clear=|()| ()
                />
            }
        })
        .await;
        golden.assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn pages() {
    let _far_away = OutOfSight::new();
    let golden = Golden::new(GOLDEN);
    for (name, candidates, finder) in [
        ("page loading", NEVER, NEVER),
        ("page failed", BROKEN, BROKEN),
        ("page refused", "refused", "noContracts"),
        ("page full", "candidates", "contracts"),
    ] {
        let api = server(&[(CANDIDATES, candidates), (FINDER, finder)]);
        let host = open_page(&api, "/tradeup", || view! { <TradeUpPage /> }).await;
        becomes(&golden, name, &host).await;
    }
    for (name, odds) in [
        ("page with a pick", "odds"),
        ("page with refused odds", "refused"),
        ("page with failed odds", BROKEN),
    ] {
        let api = server(&[
            (CANDIDATES, "candidates"),
            (FINDER, "contracts"),
            (ODDS, odds),
        ]);
        let host = open_page(&api, "/tradeup", || view! { <TradeUpPage /> }).await;
        until(|| exists(&host, "li input")).await;
        click(&find(&host, "li input")).await;
        becomes(&golden, name, &host).await;
    }
}
