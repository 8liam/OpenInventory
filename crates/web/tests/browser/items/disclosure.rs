//! `highlight-disclosure.test.tsx`, ported, with the panel's keyboard and scroll behaviour.

use super::samples::sample;
use crate::support::{
    all, button, click, exists, find, fire, focused, maybe, mount, press, settle, shows_text,
};
use leptos::prelude::*;
use oi_web::components::highlight_disclosure::{CLOSE, HighlightDisclosure};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{Element, HtmlElement, KeyboardEvent, KeyboardEventInit};

const TRIGGER: &str = "button[aria-expanded]";

fn panel() -> Option<HtmlElement> {
    maybe(&document().body().unwrap(), "section[tabindex='-1']")
}

fn expanded(trigger: &Element) -> bool {
    trigger.get_attribute("aria-expanded").as_deref() == Some("true")
}

fn top_of(element: &HtmlElement) -> f64 {
    let top = element.style().get_property_value("top").unwrap();
    top.trim_end_matches("px").parse().unwrap()
}

/// Tab where the focus is; whether the browser is left to move the focus itself.
async fn tab(backwards: bool) -> bool {
    let options = KeyboardEventInit::new();
    options.set_key("Tab");
    options.set_shift_key(backwards);
    options.set_bubbles(true);
    options.set_cancelable(true);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &options).unwrap();
    let proceed = focused().unwrap().dispatch_event(&event).unwrap();
    settle().await;
    proceed
}

#[wasm_bindgen_test]
async fn a_plain_item_has_no_disclosure() {
    let host = mount(|| view! { <HighlightDisclosure item=sample("plain") /> }).await;
    assert!(!exists(&host, "*"));
}

#[wasm_bindgen_test]
async fn it_opens_on_click_and_escape_returns_to_the_trigger() {
    let host = mount(|| view! { <HighlightDisclosure item=sample("lowFloat") /> }).await;
    let trigger = find(&host, TRIGGER);
    assert!(!expanded(&trigger));
    click(&trigger).await;
    assert!(expanded(&trigger));
    let opened = panel().unwrap();
    assert!(shows_text(&opened, "Float 0.0004"));
    assert_eq!(
        trigger.get_attribute("aria-controls").as_deref(),
        Some(&*opened.id())
    );
    assert_eq!(focused().as_ref(), Some(&opened));
    press("Escape").await;
    assert!(!expanded(&trigger) && panel().is_none());
    assert_eq!(focused(), Some(trigger));
}

#[wasm_bindgen_test]
async fn it_closes_on_a_second_click_on_close_and_on_a_press_outside() {
    let host = mount(|| {
        view! {
            <button type="button">"outside"</button>
            <HighlightDisclosure item=sample("lowFloat") />
        }
    })
    .await;
    let trigger = find(&host, TRIGGER);
    click(&trigger).await;
    click(&trigger).await;
    assert!(panel().is_none());
    click(&trigger).await;
    click(&button(&panel().unwrap(), CLOSE)).await;
    assert!(panel().is_none());
    assert_eq!(focused().as_ref(), Some(&trigger));
    click(&trigger).await;
    let outside = button(&host, "outside");
    click(&outside).await;
    assert!(panel().is_none() && !expanded(&trigger));
    assert_eq!(focused(), Some(outside));
}

#[wasm_bindgen_test]
async fn clicks_do_not_reach_the_row_behind_it() {
    let clicks = RwSignal::new(0);
    let host = mount(move || {
        view! {
            <div on:click=move |_| clicks.update(|count| *count += 1)>
                <HighlightDisclosure item=sample("lowFloat") />
            </div>
        }
    })
    .await;
    click(&find(&host, TRIGGER)).await;
    click(&panel().unwrap()).await;
    assert!(panel().is_some());
    assert_eq!(clicks.get_untracked(), 0);
}

#[wasm_bindgen_test]
async fn tab_walks_the_panel_and_leaves_through_the_trigger() {
    let host = mount(|| view! { <HighlightDisclosure item=sample("lowFloat") /> }).await;
    let trigger = find(&host, TRIGGER);
    click(&trigger).await;
    assert!(!tab(false).await);
    assert_eq!(focused(), Some(button(&panel().unwrap(), CLOSE)));
    assert!(!tab(true).await);
    assert_eq!(focused(), panel());
    // Before the start: the trigger, and the key does nothing more.
    assert!(!tab(true).await);
    assert!(panel().is_none());
    assert_eq!(focused().as_ref(), Some(&trigger));
    click(&trigger).await;
    tab(false).await;
    // Past the end: the trigger, and the browser moves on from there.
    assert!(tab(false).await);
    assert!(panel().is_none());
    assert_eq!(focused(), Some(trigger));
}

#[wasm_bindgen_test]
async fn it_follows_its_trigger_and_closes_once_that_scrolls_away() {
    let host = mount(|| {
        view! {
            <div class="scroller" style="height: 100px; overflow: auto">
                <div style="height: 40px"></div>
                <HighlightDisclosure item=sample("lowFloat") />
                <div style="height: 1000px"></div>
            </div>
        }
    })
    .await;
    let scroller = find(&host, ".scroller");
    let trigger = find(&host, TRIGGER);
    click(&trigger).await;
    let opened = panel().unwrap();
    let before = top_of(&opened);
    scroller.set_scroll_top(20);
    fire(&scroller, "scroll").await;
    assert_eq!(top_of(&opened), before - 20.0);
    scroller.set_scroll_top(400);
    fire(&scroller, "scroll").await;
    assert!(panel().is_none());
    assert_eq!(focused(), Some(trigger));
}

#[wasm_bindgen_test]
async fn it_goes_with_its_row() {
    let mut host = mount(|| view! { <HighlightDisclosure item=sample("lowFloat") /> }).await;
    click(&all(&host, TRIGGER)[0]).await;
    assert!(panel().is_some());
    host.unmount();
    assert!(panel().is_none());
}
