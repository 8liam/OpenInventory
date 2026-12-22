//! `item-cell.test.tsx`, ported.

use super::samples::{OutOfSight, Routed, charm, listed, sample, view_of};
use crate::support::{all, click, exists, find, fire, mount, shows_text, text_of};
use leptos::prelude::*;
use oi_core::copy;
use oi_core::items::types::{CharmView, ItemView, TerminalView};
use oi_web::components::item_cell::{ItemCell, STICKER_SIZE};
use oi_web::dom::local_date_time;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlDialogElement, MouseEvent, MouseEventInit};

const EXPIRES_AT: i64 = 1_767_225_600_000;

fn terminal(is_active: bool, location_id: &str) -> ItemView {
    ItemView {
        terminal: Some(TerminalView {
            is_active,
            expires_at: Some(EXPIRES_AT),
            is_final_offer: false,
        }),
        location_id: location_id.to_owned(),
        ..view_of("activeTerminal")
    }
}

#[wasm_bindgen_test]
async fn only_an_active_terminal_in_the_inventory_links_to_its_offers() {
    for (is_active, location, linked) in [
        (true, "inventory", true),
        (true, "unit-1", false),
        (false, "inventory", false),
    ] {
        let item = listed(terminal(is_active, location));
        let host = mount(move || {
            view! {
                <Routed>
                    <ItemCell item=item />
                </Routed>
            }
        })
        .await;
        let state = if is_active {
            copy::terminal::ACTIVE
        } else {
            copy::terminal::SEALED
        };
        let line = format!(
            "{state} · {} {}",
            copy::terminal::EXPIRES,
            local_date_time(EXPIRES_AT)
        );
        assert!(shows_text(&host, &line), "{}", text_of(&host));
        let links = all(&host, "a");
        assert_eq!(links.len(), usize::from(linked), "{location}");
        if let Some(link) = links.first() {
            assert_eq!(link.get_attribute("href").as_deref(), Some("/terminals"));
            assert_eq!(text_of(link), copy::terminal::VIEW_OFFER);
        }
    }
}

#[wasm_bindgen_test]
async fn the_highlight_player_never_reaches_the_row() {
    let reel = CharmView {
        video_url: Some("/v.webm".to_owned()),
        ..charm("Reel")
    };
    let with_charm = ItemView {
        charms: vec![reel],
        ..view_of("plain")
    };
    for item in [sample("looseCharm"), listed(with_charm)] {
        let clicks = RwSignal::new(0);
        let host = mount(move || {
            view! {
                <Routed>
                    <div on:click=move |_| clicks.update(|count| *count += 1)>
                        <ItemCell item=item />
                    </div>
                </Routed>
            }
        })
        .await;
        click(&find(&host, "button[aria-label^='Play']")).await;
        let dialog: HtmlDialogElement = find(&host, "dialog").unchecked_into();
        assert!(dialog.open());
        // A cancelled backdrop click also keeps a surrounding label from toggling its checkbox.
        let options = MouseEventInit::new();
        options.set_bubbles(true);
        options.set_cancelable(true);
        let backdrop = MouseEvent::new_with_mouse_event_init_dict("click", &options).unwrap();
        assert!(!dialog.dispatch_event(&backdrop).unwrap());
        assert!(!dialog.open());
        assert_eq!(clicks.get_untracked(), 0);
    }
}

#[wasm_bindgen_test]
async fn a_sticker_whose_image_fails_keeps_its_name_and_size() {
    let _far_away = OutOfSight::new();
    let host = mount(|| {
        view! {
            <Routed>
                <ItemCell item=sample("gem") />
            </Routed>
        }
    })
    .await;
    fire(&find(&host, "img[alt='Sticker | Crown (Foil)']"), "error").await;
    let fallback = find(&host, "span[role=img][aria-label='Sticker | Crown (Foil)']");
    let size = format!("{STICKER_SIZE}px");
    let style = fallback.style();
    assert_eq!(style.get_property_value("width").unwrap(), size);
    assert_eq!(style.get_property_value("height").unwrap(), size);
}

#[wasm_bindgen_test]
async fn a_narrow_row_offers_the_reasons_behind_a_button() {
    let host = mount(|| {
        view! {
            <Routed>
                <ItemCell item=sample("gem") compact=true />
            </Routed>
        }
    })
    .await;
    let trigger = find(&host, "button[aria-expanded]");
    assert_eq!(text_of(&trigger), "T1+3");
    // The chips a wide row shows are not drawn as well.
    assert!(!exists(&host, "[class~='@container']"));
}
