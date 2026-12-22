//! The inspect button, dialog and card tests, ported.

use super::samples::{charm, listed, sample, sticker, view_of};
use crate::support::{
    Mounted, all, button, click, exists, find, focused, mount, press, shows_text, text_of, until,
};
use leptos::prelude::*;
use oi_core::items::types::{CharmView, ItemView};
use oi_web::components::item_inspect::{BUTTON_LABEL, ItemInspectButton};
use oi_web::components::item_inspect_card::{ItemInspectCard, label};
use oi_web::components::item_inspect_dialog::CLOSE_LABEL;
use oi_web::dom::local_date_time;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{Element, HtmlDialogElement};

const NOW: i64 = 1_767_225_600_000;
const DAY_MS: i64 = 86_400_000;

/// The value beside `name` in the details list.
fn fact(card: &Element, name: &str) -> Option<String> {
    let mut rows = all(card, "dl > div").into_iter();
    let row = rows.find(|row| text_of(&find(row, "dt")) == name)?;
    Some(text_of(&find(&row, "dd")))
}

macro_rules! card {
    ($item:expr) => {{
        let item = listed($item);
        mount(move || view! { <ItemInspectCard item=item currency="USD" now=NOW /> }).await
    }};
}

#[wasm_bindgen_test]
async fn stickers_and_charms_are_listed_and_their_values_added_up() {
    let card = card!(ItemView {
        stickers: vec![
            sticker("Sticker | Crown", Some(10.0)),
            sticker("Sticker | Titan", Some(2.75)),
            sticker("Sticker | Unpriced", None),
        ],
        charms: vec![CharmView {
            pattern: Some(77),
            price: Some(3.0),
            ..charm("Charm | Lil Ava")
        }],
        ..view_of("plain")
    });
    let rows: Vec<String> = all(&card, "li").iter().map(|row| text_of(row)).collect();
    assert_eq!(
        rows,
        [
            "1Sticker | Crown$10.00",
            "2Sticker | Titan$2.75",
            "3Sticker | Unpriced",
            "Charm | Lil AvaPattern #77$3.00",
        ]
    );
    assert_eq!(
        fact(&card, label::STICKERS_VALUE).as_deref(),
        Some("$12.75")
    );
    assert_eq!(fact(&card, label::CHARMS_VALUE).as_deref(), Some("$3.00"));
}

#[wasm_bindgen_test]
async fn facts_that_are_not_known_are_left_out() {
    let card = card!(ItemView {
        stickers: vec![sticker("Sticker | Crown", None)],
        wear: None,
        ..view_of("plain")
    });
    assert_eq!(fact(&card, label::PRICE).as_deref(), Some("$12.50"));
    assert_eq!(fact(&card, label::LOCATION).as_deref(), Some("Inventory"));
    for name in [
        label::STICKERS_VALUE,
        label::CHARMS_VALUE,
        label::COLLECTIONS,
        label::TRADE_LOCK,
        label::NOTE,
    ] {
        assert_eq!(fact(&card, name), None, "{name}");
    }
    assert!(!exists(&card, "[role=meter]") && !exists(&card, "a"));
    let card = mount(|| view! { <ItemInspectCard item=sample("plain") now=NOW /> }).await;
    assert_eq!(fact(&card, label::PRICE), None);
}

#[wasm_bindgen_test]
async fn a_trade_lock_shows_only_while_it_lasts() {
    let until = NOW + DAY_MS;
    let locked = |tradable_after| ItemView {
        tradable_after: Some(tradable_after),
        ..view_of("plain")
    };
    let card = card!(locked(until));
    assert_eq!(fact(&card, label::TRADE_LOCK), Some(local_date_time(until)));
    let card = card!(locked(NOW - 1));
    assert_eq!(fact(&card, label::TRADE_LOCK), None);
}

#[wasm_bindgen_test]
async fn an_item_with_nothing_to_inspect_has_no_button() {
    let host = mount(|| view! { <ItemInspectButton item=sample("storedTerminal") /> }).await;
    assert!(!exists(&host, "*"));
}

type Host = Mounted<<View<AnyView> as leptos::tachys::view::Render>::State>;

/// The button inside a clickable row, opened, and the clicks the row has had.
async fn open_dialog() -> (Host, HtmlDialogElement, RwSignal<u32>) {
    let clicks = RwSignal::new(0);
    let host = mount(move || {
        view! {
            <div
                on:click=move |_| clicks.update(|count| *count += 1)
                on:keydown=move |_| clicks.update(|count| *count += 1)
            >
                <ItemInspectButton item=sample("plain") currency="USD" />
            </div>
        }
        .into_any()
    })
    .await;
    click(&button(&host, &format!("{BUTTON_LABEL}: AK-47 | Redline"))).await;
    let dialog = find(&host, "dialog").unchecked_into();
    (host, dialog, clicks)
}

#[wasm_bindgen_test]
async fn the_button_opens_a_named_dialog_without_touching_the_row() {
    let (host, dialog, clicks) = open_dialog().await;
    assert!(dialog.open());
    let title = dialog.get_attribute("aria-labelledby").unwrap();
    let title = document().get_element_by_id(&title).unwrap();
    assert_eq!(text_of(&title), "AK-47 | Redline");
    assert!(shows_text(&dialog, "$12.50"));
    press("a").await;
    click(&button(&dialog, CLOSE_LABEL)).await;
    until(|| !exists(&host, "dialog")).await;
    assert_eq!(focused(), Some(find(&host, "button")));
    assert_eq!(clicks.get_untracked(), 0);
}

#[wasm_bindgen_test]
async fn only_a_click_that_starts_on_the_backdrop_closes_the_dialog() {
    let (host, dialog, _) = open_dialog().await;
    // Pressed on the card, released on the backdrop: the browser clicks the dialog itself.
    crate::support::fire(&find(&dialog, "h2"), "pointerdown").await;
    dialog.click();
    assert!(dialog.open());
    click(&dialog).await;
    until(|| !exists(&host, "dialog")).await;
}
