use super::config::{
    CONTENT_CLASS, DRAG_STRIP_CLASS, FRAME_CLASS, HEADER_ACCOUNT_CLASS, HEADER_CLASS, MAIN_CLASS,
    MAIN_ID, SIDEBAR_ACCOUNT_CLASS, SIDEBAR_CLASS, SIDEBAR_LOGO_CLASS, SKIP_LINK, SKIP_LINK_CLASS,
};
use super::nav::{Sidebar, TabBar};
use crate::components::account_gate::AccountGate;
use crate::components::account_switcher::AccountSwitcher;
use crate::components::add_account_dialog::AddAccountDialog;
use crate::components::auth_gate::AuthGate;
use crate::components::inventory_prefetch::InventoryPrefetch;
use crate::components::login_outcome::LoginOutcome;
use crate::components::logo::Logo;
use crate::components::stale_banner::StaleBanner;
use crate::components::sync_error::SyncError;
use crate::components::transfer_status::TransferStatus;
use crate::dom::{element_by_id, focus};
use crate::router::use_router;
use leptos::ev::MouseEvent;
use leptos::prelude::*;

/// What every page sits in: navigation, the account switcher, banners and the gates that decide
/// whether the page can be shown.
#[component]
pub fn AppShell(
    /// The current page.
    children: ChildrenFn,
) -> impl IntoView {
    let pathname = use_router().pathname();
    let page = StoredValue::new(children);
    view! {
        // Outside the gate, so loading, error and sign-in screens can drag the window too.
        <div aria-hidden="true" class=DRAG_STRIP_CLASS></div>
        <AuthGate>
            <InventoryPrefetch />
            <AddAccountDialog />
            <a href=format!("#{MAIN_ID}") class=SKIP_LINK_CLASS on:click=skip_to_main>
                {SKIP_LINK}
            </a>
            <div class=FRAME_CLASS>
                <aside class=SIDEBAR_CLASS>
                    <div class=SIDEBAR_LOGO_CLASS>
                        <Logo />
                    </div>
                    <Sidebar />
                    <AccountSwitcher class=SIDEBAR_ACCOUNT_CLASS />
                </aside>

                <header class=HEADER_CLASS>
                    <Logo compact_below_360=true />
                    <AccountSwitcher class=HEADER_ACCOUNT_CLASS />
                </header>

                // Pages scroll their own content; main scrolls only what can't shrink further (a
                // short window).
                <div class=CONTENT_CLASS>
                    <main id=MAIN_ID tabindex="-1" class=MAIN_CLASS>
                        <LoginOutcome />
                        <StaleBanner />
                        <SyncError />
                        <AccountGate pathname=pathname>
                            {page.with_value(|page| page())}
                        </AccountGate>
                    </main>
                    <TransferStatus />
                </div>

                <TabBar />
            </div>
        </AuthGate>
    }
}

fn skip_to_main(event: MouseEvent) {
    event.prevent_default();
    if let Some(main) = element_by_id(MAIN_ID) {
        focus(&main);
    }
}
