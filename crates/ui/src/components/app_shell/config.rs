use crate::assets::icons;
use crate::state::Route;
use gpui::{Pixels, px};

pub const SIDEBAR_ICON_SIZE: f32 = 15.0;
pub const TAB_ICON_SIZE: f32 = 17.0;
pub const SKELETON_TAB_ICON_SIZE: f32 = 18.0;
/// On a Mac the window's buttons sit in the sidebar's corner.
pub const LOGO_TOP: Pixels = if cfg!(target_os = "macos") {
    px(48.0)
} else {
    px(16.0)
};
/// In a narrow window they sit at the start of the header.
pub const HEADER_LEFT: Pixels = if cfg!(target_os = "macos") {
    px(84.0)
} else {
    px(16.0)
};
pub const NAVIGATION: &str = "Primary";

pub fn not_ported(page: &str) -> String {
    format!("{page} is not part of this preview yet. The Dashboard is.")
}

pub const SIGN_IN_NOT_PORTED: &str = "Signing in is not part of this preview yet. Add an account in the current app, which uses the same data folder, then start this one again.";

pub const fn icon_of(route: Route) -> &'static str {
    match route {
        Route::Dashboard => icons::DASHBOARD,
        Route::Items => icons::BOXES,
        Route::Storage => icons::PACKAGE,
        Route::Cases => icons::PACKAGE_OPEN,
        Route::Terminals => icons::LAPTOP,
        Route::TradeUp => icons::TRADE,
        Route::Watchlist => icons::EYE,
        Route::Settings => icons::SETTINGS,
    }
}
