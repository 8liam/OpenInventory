use super::choose::ChooseAccount;
use super::config::{STATUSES_CLASS, page_title};
use super::notice::PartialNotice;
use crate::client::{Scope, post_json, use_account_scope, use_app_snapshot, use_scoped_accounts};
use crate::components::account_status::AccountStatus;
use crate::components::page_header::{PageHeader, restore_focus_to_heading};
use crate::dom::after_render;
use crate::signals::depend_on;
use crate::view::{keyed, renewed};
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::accounts::config::{ALL_ACCOUNTS_ROUTES, UNGATED_ROUTES};
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AccountScoped, AccountState, AuthStatus};
use std::collections::HashSet;

/// What stands in the page's place. The page is mounted anew whenever this changes, so filters,
/// selections and drafts never carry over from one account to another.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Gate {
    /// A page such as Settings, which holds no account-scoped drafts. It stays mounted when
    /// removing the selected account changes scope, so its focus recovery can finish.
    Ungated(String),
    Choose,
    NotReady,
    Ready(Option<Scope>),
}

fn is_ungated(pathname: &str) -> bool {
    UNGATED_ROUTES.contains(&pathname)
}

/// Decides what a page sees: its account's data once connected, the account's progress or
/// error while not, or a prompt to pick an account on pages that act on exactly one.
/// Accounts connect lazily, so viewing one is what asks the server to connect it.
#[component]
pub fn AccountGate(
    /// The current route, to know whether it can show every account at once.
    #[prop(into)]
    pathname: Signal<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let scope = use_account_scope();
    let scoped = use_scoped_accounts();
    let has_ready_account = Memo::new(move |_| {
        let scoped = scoped.read();
        let mut accounts = scoped.iter();
        accounts.any(|account| account.snapshot.auth.status() == AuthStatus::Ready)
    });
    restore_focus_once_ready(scope, has_ready_account, pathname);
    connect_idle_accounts(scoped);

    let gate = Memo::new(move |_| {
        let pathname = pathname.read();
        if is_ungated(&pathname) {
            Gate::Ungated(pathname.clone())
        } else if *scope.read() == Some(Scope::All)
            && !ALL_ACCOUNTS_ROUTES.contains(&pathname.as_str())
        {
            Gate::Choose
        } else if has_ready_account.get() {
            Gate::Ready(scope.get())
        } else {
            Gate::NotReady
        }
    });
    renewed(gate, move |gate| match gate {
        Gate::Ungated(_) => children().into_any(),
        Gate::Choose => view! {
            <Title pathname=pathname />
            <ChooseAccount pathname=pathname />
        }
        .into_any(),
        Gate::NotReady => view! {
            <Title pathname=pathname />
            <div class=STATUSES_CLASS>
                {keyed(
                    scoped.into(),
                    |_, account| account.account.steam_id.clone(),
                    |account| view! { <AccountStatus account=account /> },
                )}
            </div>
        }
        .into_any(),
        Gate::Ready(_) => view! {
            <PartialNotice scoped=scoped />
            {children()}
        }
        .into_any(),
    })
}

#[component]
fn Title(pathname: Signal<String>) -> impl IntoView {
    let title = Memo::new(move |_| page_title(&pathname.read()));
    move || {
        title
            .get()
            .map(|title| view! { <PageHeader title=title /> })
    }
}

/// The status card a page replaces takes its focused button with it; the page's heading takes
/// focus then.
fn restore_focus_once_ready(
    scope: Memo<Option<Scope>>,
    has_ready_account: Memo<bool>,
    pathname: Signal<String>,
) {
    Effect::new(move |previous: Option<(Option<Scope>, bool)>| {
        let now = (scope.get(), has_ready_account.get());
        let became_ready = previous.is_some_and(|(scope, ready)| scope == now.0 && !ready && now.1);
        if became_ready && !is_ungated(&pathname.read_untracked()) {
            after_render(|| restore_focus_to_heading(None));
        }
        now
    });
}

/// Asks the server once for each account in view that has not been connected yet, and again with
/// the next snapshot when the request failed.
fn connect_idle_accounts(scoped: Memo<Vec<AccountState>>) {
    let snapshot = use_app_snapshot();
    let asked = StoredValue::new(HashSet::<String>::new());
    Effect::new(move |_| {
        depend_on(&snapshot);
        for account in scoped.read().iter() {
            let idle = account.snapshot.auth.status() == AuthStatus::Idle;
            let account_id = account.account.steam_id.clone();
            let first = || asked.try_update_value(|asked| asked.insert(account_id.clone()));
            if !idle || first() != Some(true) {
                continue;
            }
            spawn_local(async move {
                let body = AccountScoped { account_id };
                if post_json(storage_api::ACCOUNT_CONNECT, &body)
                    .await
                    .is_err()
                {
                    asked.try_update_value(|asked| asked.remove(&body.account_id));
                }
            });
        }
    });
}
