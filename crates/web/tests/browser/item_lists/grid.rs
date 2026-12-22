//! `item-grid.test.tsx`, ported, and the keyboard.

use super::samples::{CSS, Items, priced, working_selection};
use crate::items::samples::Routed;
use crate::support::{
    all, button, click, exists, find, focused, mount, named, press, settle, shows_text, until,
};
use leptos::prelude::*;
use oi_web::components::item_grid::{ItemGrid, SELECT_ALL_LABEL};
use oi_web::components::item_grid_card::CARD_INDEX_ATTRIBUTE;
use wasm_bindgen_test::wasm_bindgen_test;

fn items(count: u32) -> Items {
    let item = |index: u32| {
        let price = f64::from(count - index);
        priced(&index.to_string(), &format!("Item {index}"), Some(price))
    };
    (0..count).map(item).collect()
}

macro_rules! grid {
    ($($props:tt)*) => {
        mount(move || {
            view! {
                <style>{CSS}</style>
                <Routed>
                    <ItemGrid currency="USD" $($props)* />
                </Routed>
            }
        })
        .await
    };
}

const CARD: &str = "[role=gridcell]";

fn focused_card() -> String {
    let card = focused().unwrap();
    card.get_attribute(CARD_INDEX_ATTRIBUTE).unwrap()
}

#[wasm_bindgen_test]
async fn a_card_per_item_in_a_grid() {
    let host = grid!(items = items(2));
    assert!(exists(&host, "[role=grid]"));
    assert_eq!(all(&host, CARD).len(), 2);
    named(&host, "[role=combobox]", "Sort items");
    assert!(!exists(&host, "input[type=checkbox]"));
    let host = grid!(items = vec![]);
    assert!(!exists(&host, "[role=grid]"));
}

#[wasm_bindgen_test]
async fn a_long_list_only_draws_what_is_near() {
    let host = grid!(items = items(2000));
    let drawn = all(&host, CARD).len();
    assert!(drawn < 150, "{drawn} cards");
    let scroller = find(&host, "[role=grid]");
    scroller.set_scroll_top(scroller.scroll_height());
    until(|| shows_text(&host, "Item 1999")).await;
    assert!(all(&host, CARD).len() < 150);
}

#[wasm_bindgen_test]
async fn cards_and_select_all_report_the_new_selection() {
    let (selection, picked) = working_selection();
    let host = grid!(items=items(3) selection=selection);
    click(&all(&host, CARD)[0]).await;
    assert_eq!(picked.get_untracked().len(), 1);
    assert_eq!(all(&host, "[aria-selected=true]").len(), 1);
    click(&named(&host, "input", SELECT_ALL_LABEL)).await;
    assert_eq!(picked.get_untracked().len(), 3);
    click(&named(&host, "input", SELECT_ALL_LABEL)).await;
    assert!(picked.get_untracked().is_empty());
}

#[wasm_bindgen_test]
async fn arrows_home_and_end_move_the_focus_and_space_picks() {
    let (selection, picked) = working_selection();
    let host = grid!(items=items(200) selection=selection);
    assert_eq!(all(&host, "[role=gridcell][tabindex='0']").len(), 1);
    all(&host, CARD)[0].focus().unwrap();
    press("ArrowRight").await;
    assert_eq!(focused_card(), "1");
    // Seven cards fit side by side in 1280px.
    press("ArrowDown").await;
    assert_eq!(focused_card(), "8");
    press("ArrowUp").await;
    press("ArrowLeft").await;
    press("ArrowLeft").await;
    assert_eq!(focused_card(), "0");
    press(" ").await;
    assert_eq!(picked.get_untracked().len(), 1);
    assert!(shows_text(&focused().unwrap(), "Item 0"));
    // The last card is not drawn yet, so the grid scrolls there first.
    press("End").await;
    until(|| focused().is_some_and(|card| shows_text(&card, "Item 199"))).await;
    assert_eq!(focused_card(), "199");
    press("Home").await;
    until(|| focused().is_some_and(|card| shows_text(&card, "Item 0"))).await;
    assert_eq!(all(&host, "[role=gridcell][tabindex='0']").len(), 1);
}

#[wasm_bindgen_test]
async fn another_order_moves_the_cards() {
    let host = grid!(items = items(3));
    assert!(shows_text(&all(&host, CARD)[0], "Item 0"));
    click(&named(&host, "[role=combobox]", "Sort items")).await;
    let options = all(&host, "[role=option]");
    let cheapest = options
        .iter()
        .find(|option| shows_text(option, "low to high"));
    click(cheapest.unwrap()).await;
    settle().await;
    assert!(shows_text(&all(&host, CARD)[0], "Item 2"));
}

#[wasm_bindgen_test]
async fn a_button_in_a_card_does_not_pick_it() {
    let (selection, picked) = working_selection();
    let host = grid!(items=items(1) selection=selection);
    let card = find(&host, CARD);
    if let Some(inspect) = all(&card, "button").first() {
        click(inspect).await;
    } else {
        button(&card, "Inspect");
    }
    assert!(picked.get_untracked().is_empty());
}
