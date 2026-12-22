use super::config::{
    HEADER_CLASS, MAIN_CLASS, ROOT_CLASS, SIDEBAR_ACCOUNT_CLASS, SIDEBAR_CLASS, SIDEBAR_LINK_CLASS,
    SIDEBAR_LOGO_CLASS, SIDEBAR_NAV_CLASS, TAB_BAR_CLASS, TAB_CLASS,
};
use crate::components::app_shell::{NAV_ITEMS, TAB_LABEL_CLASS};
use crate::components::loading_region::LoadingRegion;
use crate::components::logo::Logo;
use crate::components::skeleton::Skeleton;
use leptos::prelude::*;

/// Shown until the server reports whether we are signed in, so a returning user sees the app
/// frame appear in place instead of a flash of the sign-in screen.
#[component]
pub fn AppShellSkeleton() -> impl IntoView {
    let links = NAV_ITEMS.iter().map(|item| {
        view! {
            <span class=SIDEBAR_LINK_CLASS>
                <Skeleton class="size-[15px]" />
                {item.label}
            </span>
        }
    });
    let tabs = NAV_ITEMS.iter().map(|item| {
        view! {
            <span class=TAB_CLASS>
                <Skeleton class="size-[18px]" />
                <span class=TAB_LABEL_CLASS>{item.label}</span>
            </span>
        }
    });
    view! {
        <LoadingRegion class=ROOT_CLASS>
            <aside class=SIDEBAR_CLASS>
                <div class=SIDEBAR_LOGO_CLASS>
                    <Logo />
                </div>
                <nav class=SIDEBAR_NAV_CLASS>{links.collect_view()}</nav>
                <div class=SIDEBAR_ACCOUNT_CLASS>
                    <Skeleton class="h-lh w-28" />
                    <Skeleton class="size-[26px] rounded-md" />
                </div>
            </aside>
            <header class=HEADER_CLASS>
                <Logo compact_below_360=true />
                <Skeleton class="h-lh w-24" />
            </header>
            <main class=MAIN_CLASS>
                <div>
                    <Skeleton class="h-7 w-40" />
                    <Skeleton class="mt-0.5 h-4 w-72 max-w-full" />
                </div>
            </main>
            <nav class=TAB_BAR_CLASS>{tabs.collect_view()}</nav>
        </LoadingRegion>
    }
}
