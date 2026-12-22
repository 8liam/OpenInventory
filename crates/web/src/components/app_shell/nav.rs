use super::config::{
    ICON_STROKE_WIDTH, NAV_ITEMS, NavItem, SIDEBAR_ICON_SIZE, SIDEBAR_LINK_CLASS,
    SIDEBAR_NAV_CLASS, TAB_BAR_CLASS, TAB_BAR_LABEL, TAB_ICON_CLASS, TAB_ICON_SIZE,
    TAB_LABEL_CLASS, TAB_LINK_CLASS,
};
use crate::icons::Icon;
use crate::router::{Link, Route};
use leptos::prelude::*;

/// Every other page starts with "/", so only an exact match marks the dashboard.
fn is_exact(to: Route) -> bool {
    to == Route::Dashboard
}

/// The navigation of a wide window.
#[component]
pub fn Sidebar() -> impl IntoView {
    let link = |&NavItem { to, label, icon }: &'static NavItem| {
        view! {
            <Link to=to exact=is_exact(to) class=SIDEBAR_LINK_CLASS>
                <Icon icon=icon size=SIDEBAR_ICON_SIZE stroke_width=ICON_STROKE_WIDTH />
                {label}
            </Link>
        }
    };
    view! { <nav class=SIDEBAR_NAV_CLASS>{NAV_ITEMS.iter().map(link).collect_view()}</nav> }
}

/// The navigation of a narrow window, along the bottom.
#[component]
pub fn TabBar() -> impl IntoView {
    let link = |&NavItem { to, label, icon }: &'static NavItem| {
        view! {
            <Link to=to exact=is_exact(to) class=TAB_LINK_CLASS>
                <span class=TAB_ICON_CLASS>
                    <Icon icon=icon size=TAB_ICON_SIZE stroke_width=ICON_STROKE_WIDTH />
                </span>
                <span class=TAB_LABEL_CLASS>{label}</span>
            </Link>
        }
    };
    view! {
        <nav class=TAB_BAR_CLASS aria-label=TAB_BAR_LABEL>
            {NAV_ITEMS.iter().map(link).collect_view()}
        </nav>
    }
}
