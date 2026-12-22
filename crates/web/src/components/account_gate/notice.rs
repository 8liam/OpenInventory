use super::config::{
    BANNER_ACTIONS_CLASS, BANNER_CLASS, BANNER_ICON_CLASS, BANNER_ICON_SIZE, BANNER_TEXT_CLASS,
    SETTINGS_LINK_CLASS,
};
use crate::components::account_actions::AccountActions;
use crate::icons::{self, Icon};
use crate::router::{Link, Route};
use leptos::prelude::*;
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::{PARTIAL_SETTINGS, partial_notice};
use oi_core::storage::types::{AccountState, AuthStatus};

/// Says which accounts in view are left out because they are not connected.
#[component]
pub fn PartialNotice(scoped: Memo<Vec<AccountState>>) -> impl IntoView {
    let notice = Memo::new(move |_| {
        let scoped = scoped.read();
        let names: Vec<_> = waiting(&scoped).map(account_name).collect();
        (!names.is_empty()).then(|| partial_notice(&names))
    });
    // One broken account can be fixed right here; otherwise every row in settings has its own
    // actions.
    let fixable = Memo::new(move |_| {
        let scoped = scoped.read();
        let mut waiting = waiting(&scoped);
        let only = waiting.next().filter(|_| waiting.next().is_none())?;
        let broken = only.snapshot.auth.status() == AuthStatus::Error;
        broken.then(|| only.account.steam_id.clone())
    });
    let shown = Memo::new(move |_| notice.read().is_some());
    let banner = move || {
        shown.get().then(|| {
            view! {
                <div class=BANNER_CLASS>
                    <p class=BANNER_TEXT_CLASS aria-hidden="true">
                        <Icon
                            icon=&icons::TRIANGLE_ALERT
                            size=BANNER_ICON_SIZE
                            class=BANNER_ICON_CLASS
                        />
                        <span>{notice}</span>
                    </p>
                    <span class=BANNER_ACTIONS_CLASS>
                        {move || fixable.get().map(|id| view! { <AccountActions steam_id=id /> })}
                        <Link to=Route::Settings class=SETTINGS_LINK_CLASS>
                            {PARTIAL_SETTINGS}
                        </Link>
                    </span>
                </div>
            }
        })
    };
    view! {
        // Always mounted, so a newly dropped account is announced politely.
        <p role="status" class="sr-only">
            {notice}
        </p>
        {banner}
    }
}

fn waiting(accounts: &[AccountState]) -> impl Iterator<Item = &AccountState> {
    let accounts = accounts.iter();
    accounts.filter(|account| account.snapshot.auth.status() != AuthStatus::Ready)
}
