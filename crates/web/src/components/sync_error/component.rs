use super::config::{
    ALERT_ICON_SIZE, ICON_CLASS, ICON_SIZE, MESSAGE_CLASS, RETRY, RETRYING, ROOT_CLASS, SPIN_CLASS,
};
use crate::client::{post_json, use_app_snapshot};
use crate::components::button::Button;
use crate::icons::{self, Icon};
use crate::stores::SETTINGS;
use crate::view::keyed;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::banner_for;
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AccountScoped, AccountState};

/// Global banners for a failed CS2 session (e.g. the game is running elsewhere), one per affected
/// account.
#[component]
pub fn SyncError() -> impl IntoView {
    let snapshot = use_app_snapshot();
    let accounts = Signal::derive(move || snapshot.read().accounts.clone());
    let named = Memo::new(move |_| snapshot.read().accounts.len() > 1);
    keyed(
        accounts,
        |_, account| account.account.steam_id.clone(),
        move |account| view! { <SyncErrorBanner account=account named=named /> },
    )
}

#[component]
fn SyncErrorBanner(
    account: Signal<AccountState>,
    /// Prefixes the banner with the account's name; set when more than one account is tracked.
    named: Memo<bool>,
) -> impl IntoView {
    let retrying = RwSignal::new(false);
    let message = Memo::new(move |_| {
        let account = account.read();
        let error = account.snapshot.sync_error.as_ref();
        let error = error.filter(|error| !error.is_empty())?;
        Some(if named.get() {
            banner_for(account_name(&account), error)
        } else {
            error.clone()
        })
    });
    let shown = Memo::new(move |_| message.read().is_some());
    let busy = Memo::new(move |_| retrying.get() || account.read().snapshot.loading_units);
    let retry = move |_| {
        retrying.set(true);
        let query = SETTINGS.with_untracked(Settings::price_query);
        let path = format!("{}?{query}", storage_api::REFRESH);
        let body = AccountScoped {
            account_id: account.read_untracked().account.steam_id.clone(),
        };
        spawn_local(async move {
            // The server republishes the failure through the snapshot, so the banner already
            // shows it.
            let _ = post_json(&path, &body).await;
            retrying.try_set(false);
        });
    };
    let spin = Signal::derive(move || {
        let class = if busy.get() { SPIN_CLASS } else { "" };
        class.to_owned()
    });
    move || {
        shown.get().then(|| {
            view! {
                <div class=ROOT_CLASS role="alert">
                    <p class=MESSAGE_CLASS>
                        <Icon icon=&icons::CIRCLE_X size=ALERT_ICON_SIZE class=ICON_CLASS />
                        <span>{message}</span>
                    </p>
                    <Button small=true disabled=busy on:click=retry>
                        <Icon icon=&icons::REFRESH_CW size=ICON_SIZE class=spin />
                        {move || if busy.get() { RETRYING } else { RETRY }}
                    </Button>
                </div>
            }
        })
    }
}
