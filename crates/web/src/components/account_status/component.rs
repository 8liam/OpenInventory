use super::config::{
    ACTIONS_CLASS, CARD_CLASS, ERROR_CLASS, HEAD_CLASS, PROGRESS_CLASS, TITLE_CLASS,
};
use crate::components::account_actions::AccountActions;
use crate::components::account_status_dot::AccountStatusDot;
use leptos::prelude::*;
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::{CONNECTING, not_ready_title};
use oi_core::storage::types::{AccountState, AuthState, AuthStatus};

/// Stands in for a page while its account isn't connected: progress, or what went wrong and what
/// to do.
#[component]
pub fn AccountStatus(#[prop(into)] account: Signal<AccountState>) -> impl IntoView {
    let title = Memo::new(move |_| not_ready_title(account_name(&account.read())));
    let status = Memo::new(move |_| account.read().snapshot.auth.status());
    let failed = Memo::new(move |_| status.get() == AuthStatus::Error);
    let error = move || {
        let account = account.read();
        account.snapshot.auth.error_message().map(str::to_owned)
    };
    let progress = move || match &account.read().snapshot.auth {
        AuthState::Connecting { detail } => detail.clone(),
        _ => CONNECTING.to_owned(),
    };
    let body = move || {
        if failed.get() {
            let steam_id = Signal::derive(move || account.read().account.steam_id.clone());
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {error}
                </p>
                <AccountActions steam_id=steam_id class=ACTIONS_CLASS />
            }
            .into_any()
        } else {
            view! {
                <p role="status" class=PROGRESS_CLASS>
                    {progress}
                </p>
            }
            .into_any()
        }
    };
    view! {
        <section class=CARD_CLASS aria-label=title>
            <div class=HEAD_CLASS>
                <AccountStatusDot status=status />
                <h2 class=TITLE_CLASS>{title}</h2>
            </div>
            {body}
        </section>
    }
}
