use crate::support::{Golden, all, click, find, mount, settle, until};
use leptos::prelude::*;
use oi_web::router::{HistoryMode, Link, Route, Search, provide_router, use_router};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{MouseEvent, MouseEventInit};

const GOLDEN: &str = include_str!("../../../../fixtures/golden/web/router.json");

fn go_to(url: &str) {
    window()
        .history()
        .unwrap()
        .replace_state_with_url(&JsValue::NULL, "", Some(url))
        .unwrap();
}

fn address() -> String {
    let location = window().location();
    location.pathname().unwrap() + &location.search().unwrap()
}

#[component]
fn Links() -> impl IntoView {
    provide_router();
    let numeric = Search::default().with("q", "123");
    view! {
        <Link to=Route::Dashboard exact=true>"link"</Link>
        <Link to=Route::Items>"link"</Link>
        <Link to=Route::Items search=numeric>"link"</Link>
        <Link to=Route::TradeUp>"link"</Link>
        <Link to=Route::Settings class="nav">"link"</Link>
    }
}

#[wasm_bindgen_test]
async fn links_render_as_tanstack_router_renders_them() {
    let visits: serde_json::Value = serde_json::from_str(GOLDEN).unwrap();
    for visit in visits["visits"].as_array().unwrap() {
        let url = visit["url"].as_str().unwrap();
        go_to(url);
        let host = mount(Links).await;
        Golden::new(&visit.to_string()).assert("links", &host);
        let expected = visit["href"].as_str().unwrap().split('#').next().unwrap();
        assert_eq!(address(), expected, "{url}");
    }
    go_to("/");
}

#[wasm_bindgen_test]
async fn clicking_a_link_opens_its_page_and_back_returns() {
    go_to("/");
    let host = mount(Links).await;
    let links = all(&host, "a");
    click(&links[3]).await;
    assert_eq!(address(), "/tradeup?view=tradeup");
    assert_eq!(
        links[3].get_attribute("aria-current").as_deref(),
        Some("page")
    );
    assert_eq!(links[0].get_attribute("aria-current"), None);
    window().history().unwrap().back().unwrap();
    until(|| address() == "/").await;
    assert_eq!(
        links[0].get_attribute("data-status").as_deref(),
        Some("active")
    );
}

#[wasm_bindgen_test]
async fn a_click_with_a_modifier_is_left_to_the_browser() {
    go_to("/");
    let left = RwSignal::new(0);
    // Stands in for the browser, which would open a tab.
    let browser = move |event: MouseEvent| {
        if !event.default_prevented() {
            left.update(|count| *count += 1);
            event.prevent_default();
        }
    };
    let host = mount(move || view! { <div on:click=browser><Links /></div> }).await;
    let options = MouseEventInit::new();
    options.set_bubbles(true);
    options.set_cancelable(true);
    let press: [fn(&MouseEventInit); 5] = [
        |options| options.set_meta_key(true),
        |options| (options.set_meta_key(false), options.set_ctrl_key(true)).1,
        |options| (options.set_ctrl_key(false), options.set_shift_key(true)).1,
        |options| (options.set_shift_key(false), options.set_alt_key(true)).1,
        |options| (options.set_alt_key(false), options.set_button(1)).1,
    ];
    for (clicks, press) in (1..).zip(press) {
        press(&options);
        let click = MouseEvent::new_with_mouse_event_init_dict("click", &options).unwrap();
        all(&host, "a")[1].dispatch_event(&click).unwrap();
        settle().await;
        assert_eq!(left.get_untracked(), clicks);
        assert_eq!(address(), "/");
    }
}

#[wasm_bindgen_test]
async fn a_search_change_keeps_the_page_mounted() {
    go_to("/settings");
    let host = mount(|| {
        provide_router();
        let router = use_router();
        let tab = move || {
            router
                .search()
                .read()
                .text("tab")
                .unwrap_or("none")
                .to_owned()
        };
        let pick = move |_| {
            let search = Search::default().with("tab", "items");
            router.navigate(Route::Settings, search, HistoryMode::Replace);
        };
        view! { <button on:click=pick>{tab}</button> }
    })
    .await;
    let button = find(&host, "button");
    assert_eq!(button.inner_text(), "none");
    let steps = window().history().unwrap().length().unwrap();
    click(&button).await;
    settle().await;
    assert_eq!(button.inner_text(), "items");
    assert_eq!(address(), "/settings?tab=items");
    assert_eq!(window().history().unwrap().length().unwrap(), steps);
    go_to("/");
}
