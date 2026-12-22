//! `unit-strip.test.tsx`, ported, and the button that scrolls to what does not fit.

use crate::support::{all, click, exists, find, mount, shows_text, until};
use leptos::prelude::*;
use oi_web::components::unit_strip::{SCROLL_LABEL, UnitStrip};
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
async fn a_labelled_group_with_no_button_when_everything_fits() {
    let host = mount(|| {
        view! {
            <UnitStrip count=2_usize class="x">
                <button type="button">"one"</button>
                <button type="button">"two"</button>
            </UnitStrip>
        }
    })
    .await;
    let group = find(&host, &format!("[role=group][aria-label='{SCROLL_LABEL}']"));
    assert_eq!(all(&group, "button").len(), 2);
    assert_eq!(all(&host, "button").len(), 2);
}

#[wasm_bindgen_test]
async fn what_does_not_fit_is_counted_and_scrolled_to() {
    let host = mount(|| {
        let cards = ["1", "2", "3", "4", "5"].map(|name| {
            view! { <p style="flex: none; width: 100px; margin: 0; height: 20px">{name}</p> }
        });
        view! {
            <style>
                ".x { display: flex; width: 250px; height: 20px; overflow: hidden; }"
            </style>
            <UnitStrip count=5_usize class="x">{cards.to_vec()}</UnitStrip>
        }
    })
    .await;
    until(|| exists(&host, "button")).await;
    assert!(shows_text(&host, "+3 more"), "{}", host.inner_html());
    let group = find(&host, "[role=group]");
    click(&find(&host, "button")).await;
    until(|| group.scroll_left() > 0).await;
    group.set_scroll_left(group.scroll_width());
    until(|| !exists(&host, "button")).await;
}
