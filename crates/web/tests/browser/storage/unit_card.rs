//! `unit-card.test.tsx` and `unit-card-layout.test.tsx`, ported.

use super::samples::{Items, item_in, list, renamed, unit};
use crate::support::{
    button, click, exists, find, focused, mount, press, settle, shows_text, type_text, until,
};
use leptos::prelude::*;
use oi_core::copy::common;
use oi_core::items::types::ItemView;
use oi_core::storage::types::StorageUnit;
use oi_core::utils::format::format_money;
use oi_web::components::unit_card::{CAPACITY, UnitCard, capacity, slots};
use wasm_bindgen_test::wasm_bindgen_test;

fn items() -> Items {
    [("1", 10.0), ("2", 5.0)]
        .map(|(id, price)| ItemView {
            price: Some(price),
            ..item_in(id, "u1")
        })
        .into_iter()
        .map(crate::items::samples::listed)
        .collect()
}

macro_rules! card {
    ($unit:expr, $($props:tt)*) => {{
        let unit = $unit;
        mount(move || {
            view! { <UnitCard unit=unit currency="USD" $($props)* /> }
        })
        .await
    }};
}

#[wasm_bindgen_test]
async fn the_count_the_value_and_how_full_it_is() {
    let host = card!(
        unit("u1", "Unit A", 2),
        items=items() selected=false on_select=|()| () on_rename=renamed
    );
    assert!(shows_text(&host, &format_money(15.0, "USD")));
    assert!(shows_text(&host, "2 items"));
    let label = slots(2, CAPACITY);
    assert!(exists(&host, &format!("[role=img][aria-label='{label}']")));
}

#[wasm_bindgen_test]
async fn a_unit_that_has_not_loaded_shows_a_dash_for_its_value() {
    let not_loaded = StorageUnit {
        loaded: false,
        ..unit("u1", "Unit A", 2)
    };
    let host = card!(
        not_loaded,
        items=items() selected=false on_select=|()| () on_rename=renamed
    );
    assert!(shows_text(&host, common::EMPTY));
    assert!(!shows_text(&host, &format_money(15.0, "USD")));
}

#[wasm_bindgen_test]
async fn pressing_the_card_selects_it() {
    let selected = RwSignal::new(false);
    let host = card!(
        unit("u1", "Unit A", 2),
        items=items()
        selected=selected
        on_select=move |()| selected.set(true)
        on_rename=renamed
    );
    let pressed = || {
        button(&host, "Unit A")
            .get_attribute("aria-pressed")
            .unwrap()
    };
    assert_eq!(pressed(), "false");
    click(&button(&host, "Unit A")).await;
    assert_eq!(pressed(), "true");
}

#[wasm_bindgen_test]
async fn the_unit_is_renamed_from_the_card_without_selecting_it() {
    let names = RwSignal::new(Vec::new());
    let selected = RwSignal::new(false);
    let host = card!(
        unit("u1", "Unit A", 2),
        items=items()
        selected=selected
        on_select=move |()| selected.set(true)
        on_rename=move |name: String| async move {
            names.update(|names: &mut Vec<String>| names.push(name));
            Ok(())
        }
    );
    click(&button(&host, oi_web::components::unit_name::EDIT_LABEL)).await;
    assert_eq!(focused().unwrap(), find(&host, "input"));
    type_text("Unit A2").await;
    press("Enter").await;
    until(|| !exists(&host, "input")).await;
    assert_eq!(names.get_untracked(), ["Unit A2"]);
    assert!(!selected.get_untracked());
}

#[wasm_bindgen_test]
async fn the_capacity_stays_on_one_line_and_the_thumbnails_give_up_the_room() {
    let pictured = list([ItemView {
        image_url: Some("a.png".to_owned()),
        ..item_in("1", "u1")
    }]);
    let host = card!(
        unit("u1", "Unit A", 1000),
        items=pictured selected=false on_select=|()| () on_rename=renamed
    );
    settle().await;
    let line = find(&host, ".whitespace-nowrap.shrink-0");
    assert!(shows_text(&line, &capacity("1,000", "1,000")));
    let thumb = find(&host, "img").parent_element().unwrap();
    let thumbs = thumb.parent_element().unwrap().class_list();
    assert!(thumbs.contains("min-w-0") && thumbs.contains("overflow-hidden"));
}
