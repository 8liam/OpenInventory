//! Every case of `tools/goldens/terminals.cases.tsx`, drawn by the Rust components.

use crate::items::samples::OutOfSight;
use crate::sample_pages::{BROKEN, NEVER, becomes, open_page, server};
use crate::support::fixtures::STEAM_ID_A;
use crate::support::{Golden, button, click, find, until};
use leptos::prelude::*;
use oi_web::components::offer_panel::OfferPanel;
use oi_web::components::terminal_activate::{ActivateTrigger, TerminalActivate};
use oi_web::routes::TerminalsPage;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/terminals.json");
const ITEMS: &str = "/api/items";
const OFFER: &str = "/api/terminals/offer";
const NEXT_OFFER: &str = "/api/terminals/next-offer";

fn panel() -> impl IntoView {
    view! { <OfferPanel terminal_id="t1" account_id=STEAM_ID_A /> }
}

#[wasm_bindgen_test]
async fn activation() {
    let golden = Golden::new(GOLDEN);
    for (name, trigger) in [
        ("activate link", ActivateTrigger::Link),
        ("activate button", ActivateTrigger::Button),
    ] {
        let api = server(&[]);
        let view = move || {
            view! {
                <TerminalActivate
                    item_id="t1"
                    account_id=STEAM_ID_A
                    name="Terminal"
                    trigger=trigger
                />
            }
        };
        let host = open_page(&api, "/", view).await;
        golden.assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn offers() {
    let _far_away = OutOfSight::new();
    let golden = Golden::new(GOLDEN);
    for (name, offer) in [
        ("offer loading", NEVER),
        ("offer failed", BROKEN),
        ("no offer", "noOffer"),
        ("offer worth more", "offer"),
        ("offer worth less", "worseOffer"),
        ("offer in another currency", "euroOffer"),
        ("final offer", "finalOffer"),
    ] {
        let api = server(&[(OFFER, offer)]);
        let host = open_page(&api, "/", panel).await;
        becomes(&golden, name, &host).await;
    }
}

#[wasm_bindgen_test]
async fn the_offer_after() {
    let _far_away = OutOfSight::new();
    let api = server(&[(OFFER, "offer"), (NEXT_OFFER, "finalOffer")]);
    let host = open_page(&api, "/", panel).await;
    until(|| !crate::support::all(&host, "dl").is_empty()).await;
    click(&button(&host, "Next offer…")).await;
    click(&find(&host, "dialog input")).await;
    click(&button(&host, "Show next offer")).await;
    becomes(&Golden::new(GOLDEN), "the offer after", &host).await;
}

#[wasm_bindgen_test]
async fn pages() {
    let _far_away = OutOfSight::new();
    let golden = Golden::new(GOLDEN);
    for (name, items) in [
        ("page loading", NEVER),
        ("page failed", BROKEN),
        ("page without terminals", "inventoryWithoutTerminals"),
        ("page full", "inventory"),
    ] {
        let api = server(&[(ITEMS, items), (OFFER, "offer")]);
        let host = open_page(&api, "/terminals", || view! { <TerminalsPage /> }).await;
        becomes(&golden, name, &host).await;
    }
}
