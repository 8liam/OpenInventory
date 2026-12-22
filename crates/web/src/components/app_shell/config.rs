use crate::icons::{self, IconRef};
use crate::router::Route;
use oi_core::copy::nav;

pub struct NavItem {
    pub to: Route,
    pub label: &'static str,
    pub icon: IconRef,
}

const fn item(to: Route, label: &'static str, icon: IconRef) -> NavItem {
    NavItem { to, label, icon }
}

pub static NAV_ITEMS: [NavItem; 8] = [
    item(Route::Dashboard, nav::DASHBOARD, &icons::LAYOUT_DASHBOARD),
    item(Route::Items, nav::ITEMS, &icons::BOXES),
    item(Route::Storage, nav::STORAGE, &icons::PACKAGE),
    item(Route::Cases, nav::CASES, &icons::PACKAGE_OPEN),
    item(Route::Terminals, nav::TERMINALS, &icons::LAPTOP),
    item(Route::TradeUp, nav::TRADEUP, &icons::ARROW_LEFT_RIGHT),
    item(Route::Watchlist, nav::WATCHLIST, &icons::EYE),
    item(Route::Settings, nav::SETTINGS, &icons::SETTINGS),
];

pub const ICON_STROKE_WIDTH: f64 = 1.75;
pub const SIDEBAR_ICON_SIZE: u32 = 15;
pub const TAB_ICON_SIZE: u32 = 17;

pub const MAIN_ID: &str = "main-content";
/// macOS hides the title bar, so this strip along the top is what moves the window.
pub const DRAG_STRIP_CLASS: &str =
    "fixed inset-x-0 top-0 z-50 hidden h-6 [-webkit-app-region:drag] desktop-mac:block";
pub const SKIP_LINK: &str = "Skip to content";
pub const SKIP_LINK_CLASS: &str = "fixed left-2 top-2 z-[60] -translate-y-20 rounded-md border border-border-strong bg-card px-3 py-2 font-medium focus:translate-y-0";
pub const FRAME_CLASS: &str = "flex h-dvh flex-col md:flex-row";
pub const SIDEBAR_CLASS: &str = "hidden w-56 shrink-0 flex-col border-r md:flex";
pub const SIDEBAR_LOGO_CLASS: &str = "px-4 py-4 desktop-mac:pt-12";
pub const SIDEBAR_NAV_CLASS: &str = "flex flex-1 flex-col gap-0.5 px-2";
/// Active page is a lime fill (ink edge on light). Inactive items get no transition, so the lime
/// arrives alone.
pub const SIDEBAR_LINK_CLASS: &str = "flex h-8 items-center gap-2.5 rounded-md border border-transparent px-2.5 text-muted-foreground transition-none data-[status=active]:border-accent-edge data-[status=active]:bg-accent data-[status=active]:font-semibold data-[status=active]:text-accent-foreground data-[status=active]:transition-colors data-[status=active]:duration-200 data-[status=active]:ease-out not-data-[status=active]:hover:bg-muted not-data-[status=active]:hover:text-foreground";
pub const SIDEBAR_ACCOUNT_CLASS: &str = "border-t px-3 py-3";
pub const HEADER_CLASS: &str =
    "flex shrink-0 items-center justify-between gap-3 border-b px-4 py-2.5 md:hidden";
pub const HEADER_ACCOUNT_CLASS: &str = "min-w-0 flex-1";
pub const TAB_BAR_LABEL: &str = "Primary";
pub const TAB_BAR_CLASS: &str =
    "flex shrink-0 border-t bg-background pb-[env(safe-area-inset-bottom)] md:hidden";
pub const TAB_LINK_CLASS: &str = "group flex min-w-0 flex-1 flex-col items-center gap-0.5 py-1.5 text-[10px] text-muted-foreground data-[status=active]:font-semibold data-[status=active]:text-foreground max-[360px]:tracking-tight max-[380px]:text-[9px]";
/// Eight tabs leave about 45px each at 360px wide: the label shrinks a step, and clips rather than
/// overlap a neighbour.
pub const TAB_LABEL_CLASS: &str = "max-w-full truncate";
/// The mobile tab's icon sits in a small lime pill when its page is open.
pub const TAB_ICON_CLASS: &str = "grid h-6 w-10 place-items-center rounded-md border border-transparent group-data-[status=active]:border-accent-edge group-data-[status=active]:bg-accent group-data-[status=active]:text-accent-foreground";
/// Holds the page and, under it, transfer banners, so a banner never moves the heading.
pub const CONTENT_CLASS: &str = "flex min-h-0 min-w-0 flex-1 flex-col";
pub const MAIN_CLASS: &str =
    "flex min-h-0 min-w-0 flex-1 flex-col gap-4 overflow-y-auto p-4 outline-none md:gap-5 md:p-6";
