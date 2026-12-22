use super::Search;
use super::config::VIEW_KEY;
use crate::routes::TradeUpView;

/// Every page of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Dashboard,
    Items,
    Storage,
    Cases,
    Terminals,
    TradeUp,
    Watchlist,
    Settings,
}

impl Route {
    pub const ALL: [Self; 8] = [
        Self::Dashboard,
        Self::Items,
        Self::Storage,
        Self::Cases,
        Self::Terminals,
        Self::TradeUp,
        Self::Watchlist,
        Self::Settings,
    ];

    pub const fn path(self) -> &'static str {
        match self {
            Self::Dashboard => "/",
            Self::Items => "/items",
            Self::Storage => "/storage",
            Self::Cases => "/cases",
            Self::Terminals => "/terminals",
            Self::TradeUp => "/tradeup",
            Self::Watchlist => "/watchlist",
            Self::Settings => "/settings",
        }
    }

    /// The page at `pathname`, or `None` for "Not Found". Case and a trailing slash don't matter.
    pub fn at(pathname: &str) -> Option<Self> {
        let path = trim_trailing_slash(pathname);
        Self::ALL
            .into_iter()
            .find(|route| route.path().eq_ignore_ascii_case(path))
    }

    /// The search this page shows in the address bar: what was asked for, with the page's own
    /// parameters filled in.
    pub(super) fn canonical_search(self, mut search: Search) -> Search {
        if self == Self::TradeUp {
            let view = TradeUpView::from_search(&search);
            search.set(VIEW_KEY, view.as_str());
        }
        search
    }
}

fn trim_trailing_slash(pathname: &str) -> &str {
    match pathname.strip_suffix('/') {
        Some("") | None => pathname,
        Some(trimmed) => trimmed,
    }
}

/// Whether a link to `route` with `link_search` points at the current page. An exact link needs
/// the same path and search; any other also covers the paths under it and extra search keys.
pub fn is_active(
    route: Route,
    link_search: &Search,
    pathname: &str,
    search: &Search,
    exact: bool,
) -> bool {
    let current = trim_trailing_slash(pathname);
    let target = route.path();
    if exact {
        return current == target && search == link_search;
    }
    let under = current
        .strip_prefix(target)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    under && search.contains(link_search)
}

#[cfg(test)]
mod tests {
    use super::{Route, is_active};
    use crate::router::Search;
    use serde_json::Value;

    const GOLDEN: &str = include_str!("../../../../fixtures/golden/web/router.json");

    fn split(url: &str) -> (&str, &str) {
        let url = url.split('#').next().unwrap_or_default();
        url.split_once('?').unwrap_or((url, ""))
    }

    fn visits() -> Vec<Value> {
        let golden: Value = serde_json::from_str(GOLDEN).unwrap();
        golden["visits"].as_array().unwrap().clone()
    }

    #[test]
    fn every_url_opens_the_page_tanstack_router_opens() {
        for visit in visits() {
            let url = visit["url"].as_str().unwrap();
            let route = Route::at(split(url).0).map(Route::path);
            assert_eq!(route, visit["route"].as_str(), "{url}");
        }
    }

    #[test]
    fn the_address_bar_shows_the_same_url() {
        for visit in visits() {
            let url = visit["url"].as_str().unwrap();
            let (path, query) = split(url);
            let Some(route) = Route::at(path) else {
                continue;
            };
            let asked = Search::parse(query);
            let canonical = route.canonical_search(asked.clone());
            let expected = visit["href"].as_str().unwrap();
            if canonical == asked {
                assert_eq!(url, expected);
            } else {
                assert_eq!(format!("{path}{canonical}"), expected);
            }
        }
    }

    #[test]
    fn the_same_links_are_active() {
        // The links the recorder draws, in order.
        let links = [
            (Route::Dashboard, "", true),
            (Route::Items, "", false),
            (Route::Items, "q=%22123%22", false),
            (Route::TradeUp, "", false),
            (Route::Settings, "", false),
        ];
        for visit in visits() {
            let url = visit["url"].as_str().unwrap();
            let (path, query) = split(url);
            let search = Search::parse(query);
            let html = visit["links"].as_str().unwrap();
            for ((route, link, exact), anchor) in links.iter().zip(html.split("</a>")) {
                let active = is_active(*route, &Search::parse(link), path, &search, *exact);
                assert_eq!(active, anchor.contains("data-status"), "{url}: {anchor}");
            }
        }
    }
}
