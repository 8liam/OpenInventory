//! `item-grid-card.test.tsx`, ported.

use crate::items::samples::{Routed, listed};
use crate::support::fixtures::item;
use crate::support::{click, exists, find, mount, named, press, shows_text};
use leptos::prelude::*;
use oi_core::copy::{common, terminal};
use oi_core::items::types::{ItemView, TerminalView};
use oi_core::utils::format::format_money;
use oi_web::components::item_grid_card::{ItemGridCard, SELECT_LABEL};
use wasm_bindgen_test::wasm_bindgen_test;

macro_rules! card {
    ($item:expr, $toggles:expr, $($props:tt)*) => {{
        let (item, toggles) = (listed($item), $toggles);
        mount(move || {
            view! {
                <Routed>
                    <ItemGridCard
                        item=item
                        currency="USD"
                        index=0_usize
                        tabbable=true
                        on_toggle=move |()| toggles.update(|count: &mut u32| *count += 1)
                        $($props)*
                    />
                </Routed>
            }
        })
        .await
    }};
}

fn in_unit() -> ItemView {
    ItemView {
        location_name: "Unit A".to_owned(),
        ..item()
    }
}

#[wasm_bindgen_test]
async fn the_name_the_price_and_the_location_if_asked() {
    let toggles = RwSignal::new(0);
    let host = card!(in_unit(), toggles, show_location=false on_focus=|()| () on_key_down=|_| ());
    assert!(shows_text(&host, "Redline"));
    assert!(shows_text(&host, &format_money(12.5, "USD")));
    assert!(!shows_text(&host, "Unit A"));
    let host = card!(in_unit(), toggles, show_location=true on_focus=|()| () on_key_down=|_| ());
    assert!(shows_text(&host, "Unit A"));
    let unpriced = ItemView {
        price: None,
        ..item()
    };
    let host = card!(unpriced, toggles, show_location=false on_focus=|()| () on_key_down=|_| ());
    assert!(shows_text(&host, common::EMPTY));
}

#[wasm_bindgen_test]
async fn a_click_toggles_a_selectable_card_once_wherever_it_lands() {
    let toggles = RwSignal::new(0);
    let host = card!(
        item(), toggles,
        show_location=false selectable=true checked=true checkbox_visible=true
        on_focus=|()| () on_key_down=|_| ()
    );
    let cell = find(&host, "[role=gridcell]");
    assert_eq!(cell.get_attribute("aria-selected").unwrap(), "true");
    click(&cell).await;
    assert_eq!(toggles.get_untracked(), 1);
    click(&named(&host, "input", SELECT_LABEL)).await;
    assert_eq!(toggles.get_untracked(), 2);
    // The padding around the checkbox.
    click(&find(&host, "label")).await;
    assert_eq!(toggles.get_untracked(), 3);
}

#[wasm_bindgen_test]
async fn a_card_that_cannot_be_picked_ignores_clicks() {
    let toggles = RwSignal::new(0);
    let host = card!(item(), toggles, show_location=false on_focus=|()| () on_key_down=|_| ());
    assert!(!exists(&host, "input"));
    click(&find(&host, "[role=gridcell]")).await;
    assert_eq!(toggles.get_untracked(), 0);
}

#[wasm_bindgen_test]
async fn keys_and_focus_reach_the_grid() {
    let toggles = RwSignal::new(0);
    let keys = RwSignal::new(Vec::new());
    let focused = RwSignal::new(0);
    let host = card!(
        item(), toggles,
        show_location=false
        on_focus=move |()| focused.update(|count| *count += 1)
        on_key_down=move |event: web_sys::KeyboardEvent| keys.update(|keys| keys.push(event.key()))
    );
    click(&find(&host, "[role=gridcell]")).await;
    press("ArrowRight").await;
    assert_eq!(keys.get_untracked(), ["ArrowRight"]);
    assert_eq!(focused.get_untracked(), 1);
}

#[wasm_bindgen_test]
async fn an_active_terminal_shows_its_state() {
    let active = ItemView {
        terminal: Some(TerminalView {
            is_active: true,
            expires_at: None,
            is_final_offer: false,
        }),
        ..item()
    };
    let toggles = RwSignal::new(0);
    let host = card!(active, toggles, show_location=false on_focus=|()| () on_key_down=|_| ());
    assert!(shows_text(&host, terminal::ACTIVE));
}
