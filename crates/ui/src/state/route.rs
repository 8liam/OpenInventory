use oi_core::copy::nav;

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
}
