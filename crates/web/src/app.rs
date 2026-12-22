//! The root of the app, and which page is open.

use crate::components::app_shell::AppShell;
use crate::router::{NOT_FOUND, Route, provide_router, use_router};
use crate::routes::{
    CasesPage, DashboardPage, ItemsPage, SettingsPage, StoragePage, TerminalsPage, TradeUpPage,
    WatchlistPage,
};
use leptos::prelude::*;

/// The whole app: the shell, and in it the page the address names.
#[component]
pub fn App() -> impl IntoView {
    provide_router();
    view! {
        <AppShell>
            <Outlet />
        </AppShell>
    }
}

/// The current page. It is remounted only when the page changes, not when its search does.
#[component]
pub fn Outlet() -> impl IntoView {
    let router = use_router();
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
