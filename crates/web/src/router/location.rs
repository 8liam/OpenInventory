use super::{Route, Search};
use crate::dom::{Guard, Phase, listen};
use leptos::prelude::*;
use wasm_bindgen::JsValue;
use web_sys::PopStateEvent;

/// Whether a navigation adds a step to the back button or replaces the current one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HistoryMode {
    #[default]
    Push,
    Replace,
}

/// The address bar as signals, and the way to change it.
#[derive(Clone, Copy)]
pub struct Router {
    pathname: RwSignal<String>,
    search: RwSignal<Search>,
}

impl Router {
    pub fn pathname(self) -> Signal<String> {
        self.pathname.into()
    }

    pub fn search(self) -> Signal<Search> {
        self.search.into()
    }

    /// Opens a page. Parameters the page always shows are added to `search`.
    pub fn navigate(self, route: Route, search: Search, mode: HistoryMode) {
        let search = route.canonical_search(search);
        write_url(&format!("{}{search}", route.path()), mode);
        self.show(route.path(), search);
    }

    fn show(self, pathname: &str, search: Search) {
        if *self.pathname.read_untracked() != *pathname {
            self.pathname.set(pathname.to_owned());
        }
        if *self.search.read_untracked() != search {
            self.search.set(search);
        }
    }

    /// Takes over the address the browser is at, adding what the page there always shows.
    fn adopt(self) {
        let (pathname, asked, hash) = current_url();
        let search = match Route::at(&pathname) {
            Some(route) => route.canonical_search(asked.clone()),
            None => asked.clone(),
        };
        if search != asked {
            write_url(&format!("{pathname}{search}{hash}"), HistoryMode::Replace);
        }
        self.show(&pathname, search);
    }
}

fn current_url() -> (String, Search, String) {
    let location = window().location();
    (
        location.pathname().unwrap_or_default(),
        Search::parse(&location.search().unwrap_or_default()),
        location.hash().unwrap_or_default(),
    )
}

fn write_url(url: &str, mode: HistoryMode) {
    let Ok(history) = window().history() else {
        return;
    };
    // Browsers refuse only when a page floods the history; the page itself still changes.
    let _ = match mode {
        HistoryMode::Push => history.push_state_with_url(&JsValue::NULL, "", Some(url)),
        HistoryMode::Replace => history.replace_state_with_url(&JsValue::NULL, "", Some(url)),
    };
}

/// Creates the router for everything below the current component.
pub fn provide_router() -> Router {
    let router = Router {
        pathname: RwSignal::new(String::new()),
        search: RwSignal::new(Search::default()),
    };
    router.adopt();
    listen(
        &window(),
        "popstate",
        Phase::Bubble,
        move |_: PopStateEvent| router.adopt(),
    )
    .until_cleanup();
    provide_context(router);
    router
}

/// The router from `provide_router`.
pub fn use_router() -> Router {
    expect_context()
}
