//! Every case of `tools/goldens/item-lists.cases.tsx`, drawn by the Rust components.

use super::samples::{CSS, gem_picked, names, own_id, sample_items};
use crate::items::samples::{OutOfSight, Routed, listed, view_of};
use crate::support::{FakeApi, Golden, click, find, mount};
use leptos::prelude::*;
use oi_core::items::types::{ItemView, TerminalView};
use oi_web::components::export_items::ExportItems;
use oi_web::components::item_cell::ItemCell;
use oi_web::components::item_grid::ItemGrid;
use oi_web::components::item_grid_card::ItemGridCard;
use oi_web::components::item_table::{ItemTable, ItemTableSkeleton};
use oi_web::components::tiers_help::TiersHelp;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/item-lists.json");

/// Mounts a view under the lists' stylesheet and compares it with the case of the same name.
macro_rules! same_dom {
    ($name:literal, $($view:tt)*) => {{
        let _api = FakeApi::install();
        let _far_away = OutOfSight::new();
        let host = mount(move || {
            view! {
                <style>{CSS}</style>
                <section>
                    <Routed>$($view)*</Routed>
                </section>
            }
        })
        .await;
        Golden::new(GOLDEN).assert($name, &find(&host, "section"));
    }};
}

#[wasm_bindgen_test]
async fn a_sealed_terminal() {
    let sealed = listed(ItemView {
        terminal: Some(TerminalView {
            is_active: false,
            expires_at: None,
            is_final_offer: false,
        }),
        ..view_of("activeTerminal")
    });
    same_dom!("cell sealed terminal", <ItemCell item=sealed />);
}

#[wasm_bindgen_test]
async fn tables() {
    same_dom!("table", <ItemTable items=sample_items() currency="USD" />);
    same_dom!(
        "table without location",
        <ItemTable items=sample_items() currency="EUR" show_location=false />
    );
    same_dom!(
        "table of all accounts with a selection",
        <ItemTable
            items=sample_items()
            currency="USD"
            account_names=names()
            selection=gem_picked()
        />
    );
    same_dom!("table skeleton", <ItemTableSkeleton show_location=false selectable=true />);
    same_dom!(
        "table skeleton of all accounts",
        <ItemTableSkeleton show_account=true selectable=true />
    );
}

macro_rules! same_card {
    ($name:literal, $item:literal, $($props:tt)*) => {
        same_dom!(
            $name,
            <ItemGridCard
                item=own_id($item)
                currency="USD"
                index=3_usize
                on_toggle=|()| ()
                on_focus=|()| ()
                on_key_down=|_| ()
                $($props)*
            />
        )
    };
}

#[wasm_bindgen_test]
async fn cards() {
    same_card!("card", "plain", show_location=true tabbable=false);
    same_card!("card bare", "bare", show_location=false tabbable=false);
    same_card!("card selectable", "plain", show_location=true selectable=true tabbable=true);
    same_card!(
        "card selected",
        "gem",
        show_location=true
        selectable=true
        checked=true
        checkbox_visible=true
        account_name="Alpha"
        tabbable=false
    );
    same_card!(
        "card of a charm",
        "looseCharm",
        show_location=true
        selectable=true
        checkbox_visible=true
        tabbable=false
    );
    same_card!("card of a terminal", "activeTerminal", show_location=true tabbable=false);
    same_card!("card of a stored terminal", "storedTerminal", show_location=false tabbable=false);
}

#[wasm_bindgen_test]
async fn grids() {
    same_dom!("grid", <ItemGrid items=sample_items() currency="USD" />);
    same_dom!(
        "grid of all accounts with a selection",
        <ItemGrid
            items=sample_items()
            currency="USD"
            account_names=names()
            selection=gem_picked()
        />
    );
    same_dom!("grid empty", <ItemGrid items=vec![] currency="USD" />);
}

#[wasm_bindgen_test]
async fn what_stands_above_the_lists() {
    same_dom!("export", <ExportItems items=sample_items() currency="USD" />);
    same_dom!("export of nothing", <ExportItems items=vec![] currency="USD" />);
    same_dom!("tiers help", <TiersHelp />);
    let host = mount(|| view! { <TiersHelp /> }).await;
    click(&find(&host, "button")).await;
    // Its place depends on a layout, which the recorder does not have.
    find(&host, "section").remove_attribute("style").unwrap();
    Golden::new(GOLDEN).assert("tiers help open", &host);
}
