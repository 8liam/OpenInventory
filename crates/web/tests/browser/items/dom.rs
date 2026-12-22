//! Every case of `tools/goldens/items.cases.tsx`, drawn by the Rust components.

use super::samples::{OutOfSight, Routed, sample};
use crate::support::{Golden, click, find, fire, mount};
use leptos::prelude::*;
use oi_core::items::dashboard_types::Holding;
use oi_web::components::account_name::AccountName;
use oi_web::components::float_bar::FloatBar;
use oi_web::components::highlight_disclosure::HighlightDisclosure;
use oi_web::components::highlight_player::HighlightPlayer;
use oi_web::components::holdings_table::{HoldingsTable, HoldingsTableSkeleton};
use oi_web::components::item_cell::ItemCell;
use oi_web::components::item_highlights::{HighlightChips, ItemHighlights, ItemTierBadge};
use oi_web::components::item_inspect::ItemInspectButton;
use oi_web::components::item_inspect_card::ItemInspectCard;
use oi_web::components::item_inspect_dialog::ItemInspectDialog;
use oi_web::components::item_label::{ItemLabel, NameFit};
use oi_web::components::item_note_chip::ItemNoteChip;
use oi_web::components::item_search::ItemSearch;
use oi_web::components::item_thumb::ItemThumb;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/items.json");

/// Mounts a view and compares it with the case of the same name.
macro_rules! same_dom {
    ($name:literal, $($view:tt)*) => {{
        let _far_away = OutOfSight::new();
        let host = mount(|| view! { $($view)* }).await;
        Golden::new(GOLDEN).assert($name, &host);
    }};
}

fn text(value: &str) -> Option<String> {
    Some(value.to_owned())
}

#[wasm_bindgen_test]
async fn thumbs() {
    same_dom!("thumb without an image", <ItemThumb size=40 />);
    same_dom!("thumb loading", <ItemThumb image_url="/a.png" rarity_color="#eb4b4b" size=40 />);
    same_dom!(
        "thumb sized by its class",
        <ItemThumb

            rarity_color="#eb4b4b"
            show_rarity_bar=false
            class="h-24 w-full"
        />
    );
}

#[wasm_bindgen_test]
async fn thumbs_that_loaded_or_failed() {
    let _far_away = OutOfSight::new();
    let host = mount(|| {
        view! { <ItemThumb image_url="/loaded.png" rarity_color="#eb4b4b" size=40 /> }
    })
    .await;
    fire(&find(&host, "img"), "load").await;
    Golden::new(GOLDEN).assert("thumb loaded", &host);
    let host = mount(|| view! { <ItemThumb image_url="/failed.png" size=40 /> }).await;
    fire(&find(&host, "img"), "error").await;
    Golden::new(GOLDEN).assert("thumb failed", &host);
}

#[wasm_bindgen_test]
async fn labels() {
    same_dom!("account name", <AccountName name="Alpha" class="mt-1" />);
    same_dom!(
        "label full",
        <ItemLabel
            name="AK-47 | Redline"

            rarity_color="#eb4b4b"
            size=32
            custom_name="Old faithful"
            compact_on_narrow=true
        >
            <span>"extra"</span>
        </ItemLabel>
    );
    same_dom!(
        "label without a skin",
        <ItemLabel
            name="Danger Zone Case"


            size=32
            name_fit=NameFit::Single
        />
    );
    same_dom!(
        "label wrapping",
        <ItemLabel name="A | B | C" size=32 name_fit=NameFit::Wrap />
    );
    same_dom!(
        "label on two lines",
        <ItemLabel name="A | B" size=32 name_fit=NameFit::Double />
    );
}

#[wasm_bindgen_test]
async fn small_parts() {
    same_dom!("float bar", <FloatBar value=0.12 value_text="0.12, Minimal Wear" />);
    same_dom!(
        "float bar with a range",
        <FloatBar value=1.7 min_wear=0.06 max_wear=0.8 value_text="x" class="mt-1" />
    );
    same_dom!("note chip", <ItemNoteChip note="bought cheap" class="mt-1" />);
    same_dom!("note chip removable", <ItemNoteChip note="x" on_remove=|()| () removing=true />);
    same_dom!("search empty", <ItemSearch value="" on_change=|_| () />);
    same_dom!("search filled", <ItemSearch value="ak" on_change=|_| () />);
}

#[wasm_bindgen_test]
async fn the_highlight_player() {
    let host = mount(|| view! { <HighlightPlayer video_url="/v.webm" title="Reel" /> }).await;
    let golden = Golden::new(GOLDEN);
    golden.assert("player closed", &host);
    click(&find(&host, "button")).await;
    golden.assert("player open", &host);
}

#[wasm_bindgen_test]
async fn highlights() {
    same_dom!(
        "highlights that fit",
        <ItemHighlights item=sample("gem")><span>"extra"</span></ItemHighlights>
    );
    same_dom!(
        "highlights counted",
        <ItemHighlights item=sample("gem") chips=HighlightChips::Count(1) />
    );
    same_dom!(
        "highlights wrapped",
        <ItemHighlights item=sample("gem") chips=HighlightChips::Wrap />
    );
    same_dom!("highlights of a plain item", <ItemHighlights item=sample("plain") />);
    same_dom!(
        "highlights of a plain item with content",
        <ItemHighlights item=sample("plain")><span>"extra"</span></ItemHighlights>
    );
    same_dom!("tier badge", <ItemTierBadge item=sample("gem") class="absolute" />);
    same_dom!("tier badge decorative", <ItemTierBadge item=sample("gem") decorative=true />);
}

#[wasm_bindgen_test]
async fn the_highlight_disclosure() {
    same_dom!("disclosure tiered", <HighlightDisclosure item=sample("gem") show_count=true />);
    same_dom!("disclosure untiered", <HighlightDisclosure item=sample("lowFloat") />);
    let host = mount(|| view! { <HighlightDisclosure item=sample("gem") /> }).await;
    click(&find(&host, "button")).await;
    let panel = find(&document().body().unwrap(), "section[tabindex='-1']");
    // Its place is tested on its own: the recorder has no layout.
    panel.remove_attribute("style").unwrap();
    let copy = document().create_element("div").unwrap();
    copy.append_child(&panel.clone_node_with_deep(true).unwrap())
        .unwrap();
    Golden::new(GOLDEN).assert("disclosure panel", &copy);
}

#[wasm_bindgen_test]
async fn cells() {
    same_dom!(
        "cell full",
        <Routed>
            <ItemCell item=sample("gem") account="Alpha" detail="Seed 661" currency="USD" />
        </Routed>
    );
    same_dom!(
        "cell compact",
        <Routed>
            <ItemCell
                item=sample("gem")
                compact=true
                name_fit=NameFit::Double
                currency="USD"
            />
        </Routed>
    );
    same_dom!(
        "cell compact plain",
        <Routed>
            <ItemCell item=sample("plain") compact=true />
        </Routed>
    );
    same_dom!(
        "cell plain",
        <Routed>
            <ItemCell item=sample("plain") name_fit=NameFit::Single />
        </Routed>
    );
    same_dom!("cell charm", <Routed><ItemCell item=sample("looseCharm") /></Routed>);
    same_dom!("cell active terminal", <Routed><ItemCell item=sample("activeTerminal") /></Routed>);
    same_dom!("cell stored terminal", <Routed><ItemCell item=sample("storedTerminal") /></Routed>);
}

#[wasm_bindgen_test]
async fn inspecting() {
    same_dom!("inspect button", <ItemInspectButton item=sample("gem") class="flex justify-end" />);
    same_dom!(
        "inspect dialog",
        <ItemInspectDialog item=sample("plain") currency="USD" on_close=|()| () />
    );
    same_dom!("inspect card full", <ItemInspectCard item=sample("gem") currency="USD" now=0 />);
    same_dom!("inspect card without prices", <ItemInspectCard item=sample("plain") now=0 />);
    same_dom!("inspect card bare", <ItemInspectCard item=sample("bare") currency="USD" now=0 />);
}

#[wasm_bindgen_test]
async fn holdings() {
    let holdings = vec![
        Holding {
            name: "Case A".to_owned(),
            image_url: None,
            rarity_color: None,
            count: 1300,
            unit_price: 1.5,
            total_value: 1950.0,
        },
        Holding {
            name: "AK-47 | Redline".to_owned(),
            image_url: text("/ak.png"),
            rarity_color: text("#eb4b4b"),
            count: 1,
            unit_price: 2.0,
            total_value: 2.0,
        },
    ];
    same_dom!(
        "holdings table",
        <Routed>
            <HoldingsTable holdings=holdings.clone() currency="USD" />
        </Routed>
    );
    same_dom!("holdings skeleton", <HoldingsTableSkeleton />);
}
