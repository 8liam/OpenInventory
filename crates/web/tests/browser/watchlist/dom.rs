//! Every case of `tools/goldens/watchlist.cases.tsx`, drawn by the Rust page.

use crate::data_table::samples::CSS;
use crate::items::samples::OutOfSight;
use crate::sample_pages::{BROKEN, NEVER, becomes, open_page, server};
use crate::support::{Golden, click, find, type_text, until};
use leptos::prelude::*;
use oi_web::routes::WatchlistPage;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/watchlist.json");
const LIST: &str = "/api/watchlist";
const SEARCH: &str = "/api/watchlist/search";
const REMOVE: &str = "/api/watchlist/remove";
/// Overrides the stylesheet that makes tables 1280px wide.
const NARROW_CSS: &str = ".overflow-auto, .overflow-hidden { width: 500px !important; }";

/// The page after a stylesheet outside its element, so the recorded DOM has none.
macro_rules! open {
    ($api:expr, $css:expr) => {{
        let style = document().create_element("style").unwrap();
        style.set_text_content(Some(&format!("{CSS}{}", $css)));
        document().head().unwrap().append_child(&style).unwrap();
        let host = open_page($api, "/watchlist", || view! { <WatchlistPage /> }).await;
        (host, Styled(style))
    }};
}

struct Styled(web_sys::Element);

impl Drop for Styled {
    fn drop(&mut self) {
        self.0.remove();
    }
}

#[wasm_bindgen_test]
async fn pages() {
    let _far_away = OutOfSight::new();
    let golden = Golden::new(GOLDEN);
    for (name, list, css) in [
        ("page loading", NEVER, ""),
        ("page failed", BROKEN, ""),
        ("page empty", "emptyWatchlist", ""),
        ("page full", "watchlist", ""),
        ("page narrow", "watchlist", NARROW_CSS),
    ] {
        let api = server(&[(LIST, list)]);
        let (host, _style) = open!(&api, css);
        becomes(&golden, name, &host).await;
    }
}

#[wasm_bindgen_test]
async fn searches() {
    let _far_away = OutOfSight::new();
    let golden = Golden::new(GOLDEN);
    for (name, found, query) in [
        ("query too short", "found", "r"),
        ("searching", NEVER, "redline"),
        ("search failed", BROKEN, "redline"),
        ("nothing found", "foundNothing", "redline"),
        ("search results", "found", "redline"),
    ] {
        let api = server(&[(LIST, "watchlist"), (SEARCH, found)]);
        let (host, _style) = open!(&api, "");
        click(&find(&host, "input")).await;
        type_text(query).await;
        becomes(&golden, name, &host).await;
    }
}

#[wasm_bindgen_test]
async fn a_failed_removal() {
    let _far_away = OutOfSight::new();
    let api = server(&[(LIST, "watchlist"), (REMOVE, BROKEN)]);
    let (host, _style) = open!(&api, "");
    until(|| crate::support::exists(&host, "[role=gridcell] button")).await;
    click(&find(&host, "[role=gridcell] button")).await;
    becomes(&Golden::new(GOLDEN), "removal failed", &host).await;
}
