//! `item-table.test.tsx` and `item-collection.test.tsx`, ported.

use super::samples::{CSS, Items, priced, working_selection};
use crate::items::samples::Routed;
use crate::support::{all, click, exists, find, mount, shows_text, text_of};
use leptos::prelude::*;
use oi_core::copy::{common, item_columns};
use oi_core::items::view_mode::ItemViewMode;
use oi_core::utils::format::format_money;
use oi_web::components::item_collection::ItemCollection;
use oi_web::components::item_table::ItemTable;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

fn items() -> Items {
    vec![
        priced("a", "AK-47 | Redline", Some(10.0)),
        priced("b", "M4A4 | Howl", Some(50.0)),
        priced("c", "AWP | Asiimov", None),
    ]
}

macro_rules! table {
    ($($props:tt)*) => {
        mount(move || {
            view! {
                <style>{CSS}</style>
                <Routed>
                    <ItemTable currency="USD" $($props)* />
                </Routed>
            }
        })
        .await
    };
}

const ROW: &str = "[role=row]";

fn has_column(host: &HtmlElement, name: &str) -> bool {
    let columns = all(host, "[role=columnheader]");
    columns.iter().any(|column| shows_text(column, name))
}

#[wasm_bindgen_test]
async fn a_grid_with_a_row_per_item_and_the_price_column() {
    let host = table!(items = items());
    assert!(exists(&host, "[role=grid]"));
    assert_eq!(all(&host, ROW).len(), 4);
    assert!(shows_text(&host, &format_money(50.0, "USD")));
    assert!(has_column(&host, item_columns::PRICE));
    // Dearest first, and what has no price last.
    let rows = all(&host, ROW);
    assert!(shows_text(&rows[1], "Howl"));
    assert!(shows_text(&rows[3], "Asiimov"));
}

#[wasm_bindgen_test]
async fn an_item_without_a_price_shows_a_dash() {
    let host = table!(items = vec![priced("c", "AWP | Asiimov", None)]);
    let cells = all(&host, "[role=gridcell]");
    assert!(cells.iter().any(|cell| text_of(cell) == common::EMPTY));
}

#[wasm_bindgen_test]
async fn the_location_column_can_be_left_out() {
    let host = table!(items = items());
    assert!(has_column(&host, item_columns::LOCATION));
    let host = table!(items=items() show_location=false);
    assert!(!has_column(&host, item_columns::LOCATION));
}

#[wasm_bindgen_test]
async fn a_checkbox_reports_the_new_set() {
    let (selection, picked) = working_selection();
    let host = table!(items=items() selection=selection);
    let boxes = all(&host, "input[type=checkbox]");
    assert_eq!(boxes.len(), 4);
    click(&boxes[1]).await;
    assert_eq!(picked.get_untracked().len(), 1);
    click(&all(&host, "input[type=checkbox]")[1]).await;
    assert!(picked.get_untracked().is_empty());
    click(&boxes[0]).await;
    assert_eq!(picked.get_untracked().len(), 3);
}

#[wasm_bindgen_test]
async fn an_empty_list_is_just_the_header() {
    let host = table!(items = vec![]);
    assert_eq!(all(&host, ROW).len(), 1);
}

#[wasm_bindgen_test]
async fn a_collection_is_a_table_or_a_grid() {
    let view = RwSignal::new(ItemViewMode::List);
    let host = mount(move || {
        view! {
            <style>{CSS}</style>
            <Routed>
                <ItemCollection view=view items=items() currency="USD" />
            </Routed>
        }
    })
    .await;
    assert!(has_column(&host, item_columns::ITEM));
    assert_eq!(all(&host, ROW).len(), 4);
    view.set(ItemViewMode::Grid);
    crate::support::settle().await;
    assert!(!exists(&host, "[role=columnheader]"));
    assert_eq!(all(&host, "[role=gridcell]").len(), 3);
    find(&host, "[data-card-index='0']");
}
