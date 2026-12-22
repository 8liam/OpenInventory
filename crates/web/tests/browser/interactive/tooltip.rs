//! `tooltip.test.tsx`, ported.

use crate::support::{all, find, hover, maybe, mount, settle, sleep, text_of};
use leptos::prelude::*;
use oi_web::components::tooltip::{SHOW_DELAY, Tooltip};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, KeyboardEvent, KeyboardEventInit};

/// One transparent pixel. It has to load: a broken image gives way to a placeholder.
const IMAGE: &str =
    "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";
const TRIGGER: &str = "span[tabindex]";

/// The bubble is at the end of the page, outside what was mounted.
fn bubble() -> Option<HtmlElement> {
    maybe(&document().body().unwrap(), "[role=tooltip]")
}

macro_rules! mount_tooltip {
    ($($props:tt)*) => {
        mount(|| view! { <Tooltip $($props)*><span>"icon"</span></Tooltip> }).await
    };
}

#[wasm_bindgen_test]
async fn focus_shows_the_kind_title_and_detail_and_blur_hides_them() {
    let host = mount_tooltip!(name="Sticker | Natus Vincere | Katowice 2014" detail="Pattern 5");
    let trigger = find(&host, TRIGGER);
    assert!(bubble().is_none());
    trigger.focus().unwrap();
    settle().await;
    let tip = bubble().unwrap();
    let lines: Vec<_> = all(&tip, "p").iter().map(|line| text_of(line)).collect();
    assert_eq!(
        lines,
        ["Sticker", "Natus Vincere | Katowice 2014", "Pattern 5"]
    );
    assert_eq!(trigger.get_attribute("aria-describedby"), Some(tip.id()));
    trigger.blur().unwrap();
    settle().await;
    assert!(bubble().is_none());
    assert!(!trigger.has_attribute("aria-describedby"));
}

#[wasm_bindgen_test]
async fn hover_waits_for_the_delay() {
    let host = mount_tooltip!(name = "Charm | Lil Ava");
    let trigger = find(&host, TRIGGER);
    hover(&trigger, true).await;
    sleep(SHOW_DELAY / 3).await;
    assert!(bubble().is_none());
    sleep(SHOW_DELAY).await;
    assert!(bubble().is_some());
    hover(&trigger, false).await;
    assert!(bubble().is_none());
}

#[wasm_bindgen_test]
async fn leaving_before_the_delay_never_shows_it() {
    let host = mount_tooltip!(name = "Charm | Lil Ava");
    let trigger = find(&host, TRIGGER);
    hover(&trigger, true).await;
    hover(&trigger, false).await;
    sleep(SHOW_DELAY * 3 / 2).await;
    assert!(bubble().is_none());
}

#[wasm_bindgen_test]
async fn escape_dismisses_it() {
    let host = mount_tooltip!(name = "Patch | Crown");
    find(&host, TRIGGER).focus().unwrap();
    settle().await;
    assert!(bubble().is_some());
    let options = KeyboardEventInit::new();
    options.set_key("Escape");
    let escape = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &options).unwrap();
    document().dispatch_event(&escape).unwrap();
    settle().await;
    assert!(bubble().is_none());
}

#[wasm_bindgen_test]
async fn a_plain_name_is_only_a_title_and_the_image_is_decorative() {
    let mut host = mount_tooltip!(name="Plain" image_url=IMAGE);
    find(&host, TRIGGER).focus().unwrap();
    settle().await;
    let tip = bubble().unwrap();
    assert_eq!(all(&tip, "p").len(), 1);
    assert_eq!(find(&tip, "img").get_attribute("alt").as_deref(), Some(""));
    host.unmount();
    assert!(bubble().is_none());
}
