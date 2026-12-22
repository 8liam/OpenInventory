//! Ports the tests of the app shell, and of the screens that stand in for it.

use super::samples::alpha;
use crate::support::fixtures::{STEAM_ID_A, app_snapshot};
use crate::support::{
    FakeApi, all, button, click, exists, find, focused, go_to, mount, named, settle, shows_text,
    text_of, until,
};
use leptos::prelude::*;
use oi_web::app::App;
use oi_web::components::connection_problem::{ConnectionProblem, Problem};
use oi_web::panic_screen::show_root_error;
use oi_web::stores::select_account;
use std::ops::Deref;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const PAGES: [(&str, &str); 8] = [
    ("Dashboard", "/"),
    ("Items", "/items"),
    ("Storage", "/storage"),
    ("Cases", "/cases"),
    ("Terminals", "/terminals"),
    ("Trade-up", "/tradeup"),
    ("Watchlist", "/watchlist"),
    ("Settings", "/settings"),
];

async fn app(url: &str) -> impl Deref<Target = HtmlElement> + use<> {
    select_account(STEAM_ID_A);
    go_to(url);
    mount(|| view! { <App /> }).await
}

/// The strips the window can be dragged by.
fn strips(host: &HtmlElement) -> usize {
    let blocks = all(host, "div").into_iter();
    blocks
        .filter(|block| block.class_list().contains("[-webkit-app-region:drag]"))
        .count()
}

#[wasm_bindgen_test]
async fn every_screen_can_be_dragged() {
    let api = FakeApi::install();
    let host = app("/settings").await;
    assert!(exists(&host, "[aria-busy=true]"));
    assert_eq!(strips(&host), 1);

    api.drop_streams(false).await;
    assert_eq!(
        text_of(&find(&host, "h1")),
        "Can't reach the OpenInventory server"
    );
    assert_eq!(strips(&host), 1);

    api.push(&app_snapshot([])).await;
    assert_eq!(text_of(&find(&host, "h1")), "Connect your Steam account");
    assert!(!exists(&host, "main"));
    assert_eq!(strips(&host), 1);

    api.push(&app_snapshot([alpha()])).await;
    assert!(exists(&host, "main"));
    assert_eq!(strips(&host), 1);
}

#[wasm_bindgen_test]
async fn the_skip_link_moves_focus_to_the_page() {
    let api = FakeApi::install();
    let host = app("/settings").await;
    api.push(&app_snapshot([alpha()])).await;
    click(&named(&host, "a", "Skip to content")).await;
    assert_eq!(focused(), Some(find(&host, "main")));
    assert_eq!(window().location().hash().unwrap(), "");
}

#[wasm_bindgen_test]
async fn both_navs_link_to_every_page_and_mark_the_current_one() {
    let api = FakeApi::install();
    let host = app("/settings").await;
    api.push(&app_snapshot([alpha()])).await;
    for nav in ["aside nav", "nav[aria-label=Primary]"] {
        let nav = find(&host, nav);
        let links = all(&nav, "a");
        let linked: Vec<_> = links
            .iter()
            .map(|link| (text_of(link), link.get_attribute("href").unwrap()))
            .collect();
        assert_eq!(
            linked,
            PAGES.map(|(name, path)| (name.to_owned(), path.to_owned()))
        );
        let active = all(&nav, "a[data-status=active]");
        assert_eq!(active.len(), 1);
        assert_eq!(text_of(&active[0]), "Settings");
    }
}

#[wasm_bindgen_test]
async fn leaving_the_page_does_not_rebuild_the_shell() {
    let api = FakeApi::install();
    let host = app("/settings").await;
    api.push(&app_snapshot([alpha()])).await;
    let main = find(&host, "main");
    click(&named(&host, "aside a", "Watchlist")).await;
    until(|| window().location().pathname().unwrap() == "/watchlist").await;
    assert!(main.is_connected());
    assert!(!exists(&host, "nav[aria-label='Settings categories']"));
}

#[wasm_bindgen_test]
async fn a_connection_problem_offers_what_can_help() {
    let _api = FakeApi::install();
    let host = mount(|| view! { <ConnectionProblem reason=Problem::Disconnected /> }).await;
    assert!(exists(&host, "[role=alert]"));
    button(&host, "Try again");
    drop(host);

    let host = mount(|| view! { <ConnectionProblem reason=Problem::Incompatible /> }).await;
    assert_eq!(
        text_of(&find(&host, "h1")),
        "This page doesn't match the server"
    );
    button(&host, "Reload page");
    assert!(!shows_text(&host, "Try again"));
}

#[wasm_bindgen_test]
async fn a_crash_replaces_the_app_with_the_way_out() {
    let root: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    root.set_id("root");
    root.set_inner_html("<section>the app</section>");
    document().body().unwrap().append_child(&root).unwrap();

    show_root_error("kaput".to_owned());
    settle().await;
    named(&root, "main", "Something went wrong");
    button(&root, "Reload the app");
    assert!(shows_text(&root, "kaput"));
    assert!(!exists(&root, "section"));

    show_root_error(String::new());
    settle().await;
    assert_eq!(all(&root, "main").len(), 1);
    assert_eq!(all(&root, "p").len(), 1);
    root.remove();
}
