use super::banner::TransferBanner;
use super::config::{REGION_CLASS, REGION_ID, REGION_LABEL};
use crate::client::use_app_snapshot;
use crate::dom::{element_by_id, focus_without_scroll};
use crate::view::keyed;
use leptos::prelude::*;

/// Global banners for running/finished transfers, one per account. They sit under the page, not
/// above its heading, so one appearing never pushes the page down. The wrapper is always mounted:
/// it is the live region that announces them and the target focus moves to when the control that
/// started a transfer goes away.
#[component]
pub fn TransferStatus() -> impl IntoView {
    let snapshot = use_app_snapshot();
    let accounts = Signal::derive(move || snapshot.read().accounts.clone());
    let named = Memo::new(move |_| snapshot.read().accounts.len() > 1);
    view! {
        <div
            id=REGION_ID
            role="status"
            aria-label=REGION_LABEL
            tabindex="-1"
            class=REGION_CLASS
        >
            {keyed(
                accounts,
                |_, account| account.account.steam_id.clone(),
                move |account| view! { <TransferBanner account=account named=named /> },
            )}
        </div>
    }
}

/// Puts focus on the transfer status region. Call it while the control that has focus is still
/// mounted and is about to go away because a transfer started, so focus never falls to `<body>`.
pub fn focus_transfer_status() {
    if let Some(region) = element_by_id(REGION_ID) {
        focus_without_scroll(&region);
    }
}
