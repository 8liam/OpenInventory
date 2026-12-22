use oi_core::accounts::config::{ALL_ACCOUNTS_ROUTES, UNGATED_ROUTES};
use oi_core::copy::{
    cases, dashboard, items, nav, settings, storage, terminal, tradeup, watchlist,
};

/// The pages, in the order of the navigation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Route {
    #[default]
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

    /// The page's address in the React app, which is how oi-core's lists name it.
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

    /// Whether the page works without a connected account, so a broken one can be fixed from it.
    pub fn is_ungated(self) -> bool {
        UNGATED_ROUTES.contains(&self.path())
    }

    /// Whether the page can show every account at once. The others act on exactly one.
    pub fn shows_all_accounts(self) -> bool {
        ALL_ACCOUNTS_ROUTES.contains(&self.path())
    }

    /// The page's heading, which says more than its name in the navigation.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Dashboard => dashboard::TITLE,
            Self::Items => items::TITLE,
            Self::Storage => storage::TITLE,
            Self::Cases => cases::TITLE,
            Self::Terminals => terminal::PAGE_TITLE,
            Self::TradeUp => tradeup::TITLE,
            Self::Watchlist => watchlist::PAGE_TITLE,
            Self::Settings => settings::TITLE,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Dashboard => nav::DASHBOARD,
            Self::Items => nav::ITEMS,
            Self::Storage => nav::STORAGE,
            Self::Cases => nav::CASES,
            Self::Terminals => nav::TERMINALS,
            Self::TradeUp => nav::TRADEUP,
            Self::Watchlist => nav::WATCHLIST,
            Self::Settings => nav::SETTINGS,
        }
    }

    /// The page's heading, which can be longer than its name in the navigation.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Dashboard => dashboard::TITLE,
            Self::Items => items::TITLE,
            Self::Storage => storage::TITLE,
            Self::Cases => cases::TITLE,
            Self::Terminals => terminal::PAGE_TITLE,
            Self::TradeUp => tradeup::TITLE,
            Self::Watchlist => watchlist::PAGE_TITLE,
            Self::Settings => settings::TITLE,
        }
    }
}
