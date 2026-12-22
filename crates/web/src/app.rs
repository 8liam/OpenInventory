//! The app shell: what every page sits in.

use crate::router::{NOT_FOUND, Route, provide_router};
use crate::routes::{
    CasesPage, DashboardPage, ItemsPage, SettingsPage, StoragePage, TerminalsPage, TradeUpPage,
    WatchlistPage,
};
use leptos::prelude::*;

/// macOS hides the title bar, so this strip along the top is what moves the window.
const DRAG_STRIP_CLASS: &str =
    "fixed inset-x-0 top-0 z-50 hidden h-6 [-webkit-app-region:drag] desktop-mac:block";

/// The whole app: the window's drag strip and the page the address names. Navigation, banners and
/// the account gate around the page come with the shell's own port.
#[component]
pub fn App() -> impl IntoView {
    provide_router();
    view! {
        // Outside the gate, so loading, error and sign-in screens can drag the window too.
        <div class=DRAG_STRIP_CLASS aria-hidden="true"></div>
        <Outlet />
    }
}

/// The current page. It is remounted only when the page changes, not when its search does.
#[component]
pub fn Outlet() -> impl IntoView {
    let router = crate::router::use_router();
    let route = Memo::new(move |_| Route::at(&router.pathname().read()));
    move || match route.get() {
        Some(Route::Dashboard) => view! { <DashboardPage /> }.into_any(),
        Some(Route::Items) => view! { <ItemsPage /> }.into_any(),
        Some(Route::Storage) => view! { <StoragePage /> }.into_any(),
        Some(Route::Cases) => view! { <CasesPage /> }.into_any(),
        Some(Route::Terminals) => view! { <TerminalsPage /> }.into_any(),
        Some(Route::TradeUp) => view! { <TradeUpPage /> }.into_any(),
        Some(Route::Watchlist) => view! { <WatchlistPage /> }.into_any(),
        Some(Route::Settings) => view! { <SettingsPage /> }.into_any(),
        None => view! { <p>{NOT_FOUND}</p> }.into_any(),
    }
}
