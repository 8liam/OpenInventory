//! One module per page. The router picks the page; the page reads its own search parameters.

mod cases;
mod dashboard;
mod items;
mod settings;
mod storage;
mod terminals;
mod trade_up;
mod watchlist;

pub use cases::CasesPage;
pub use dashboard::DashboardPage;
pub use items::ItemsPage;
pub use settings::SettingsPage;
pub use storage::StoragePage;
pub use terminals::TerminalsPage;
pub use trade_up::{TradeUpPage, view_from_search};
pub use watchlist::WatchlistPage;
