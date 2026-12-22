use crate::pages::cases::CasesPage;
use crate::pages::dashboard::DashboardPage;
use crate::pages::items::ItemsPage;
use crate::pages::settings::SettingsPage;
use crate::pages::storage::StoragePage;
use crate::pages::terminals::TerminalsPage;
use crate::pages::trade_up::TradeUpPage;
use crate::pages::watchlist::WatchlistPage;
use crate::state::{AppState, Route, Scope};
use gpui::{AnyElement, App, Entity, IntoElement, Window, prelude::*};

/// What a page was opened for. Another key means a new page, so filters, selections and drafts
/// never carry over from one account to the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageKey {
    pub route: Route,
    /// `None` for a page that is not about the accounts in view.
    pub scope: Option<Scope>,
}

/// The open page.
pub enum Page {
    Dashboard(Entity<DashboardPage>),
    Items(Entity<ItemsPage>),
    Storage(Entity<StoragePage>),
    Cases(Entity<CasesPage>),
    Terminals(Entity<TerminalsPage>),
    TradeUp(Entity<TradeUpPage>),
    Watchlist(Entity<WatchlistPage>),
    Settings(Entity<SettingsPage>),
}

impl Page {
    pub fn open(route: Route, app: Entity<AppState>, window: &mut Window, cx: &mut App) -> Self {
        match route {
            Route::Dashboard => Self::Dashboard(cx.new(|cx| DashboardPage::new(app, cx))),
            Route::Items => Self::Items(cx.new(|cx| ItemsPage::new(app, window, cx))),
            Route::Storage => Self::Storage(cx.new(|cx| StoragePage::new(app, window, cx))),
            Route::Cases => Self::Cases(cx.new(|cx| CasesPage::new(app, window, cx))),
            Route::Terminals => Self::Terminals(cx.new(|cx| TerminalsPage::new(app, window, cx))),
            Route::TradeUp => Self::TradeUp(cx.new(|cx| TradeUpPage::new(app, window, cx))),
            Route::Watchlist => Self::Watchlist(cx.new(|cx| WatchlistPage::new(app, window, cx))),
            Route::Settings => Self::Settings(cx.new(|cx| SettingsPage::new(app, window, cx))),
        }
    }

    pub fn element(&self) -> AnyElement {
        match self {
            Self::Dashboard(page) => page.clone().into_any_element(),
            Self::Items(page) => page.clone().into_any_element(),
            Self::Storage(page) => page.clone().into_any_element(),
            Self::Cases(page) => page.clone().into_any_element(),
            Self::Terminals(page) => page.clone().into_any_element(),
            Self::TradeUp(page) => page.clone().into_any_element(),
            Self::Watchlist(page) => page.clone().into_any_element(),
            Self::Settings(page) => page.clone().into_any_element(),
        }
    }
}
