use super::config::{ADD_ICON_SIZE, ADD_OPTION_ID};
use crate::components::account_status_dot::AccountStatusDot;
use crate::components::select::SelectOption;
use crate::icons::{self, Icon};
use crate::view::Slot;
use leptos::prelude::*;
use oi_core::accounts::account_names::{account_name, auth_status_text, label_text};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::accounts::types::AccountLabel;
use oi_core::copy::accounts::{ADD, ALL, all_summary, option_hint};
use oi_core::storage::types::{AccountState, AuthStatus};

/// What the list says about an account. The options are built only when this changes, not with
/// every push from the server.
#[derive(Clone, PartialEq)]
pub struct Entry {
    steam_id: String,
    name: String,
    label: Option<AccountLabel>,
    status: AuthStatus,
}

impl Entry {
    pub fn of(account: &AccountState) -> Self {
        Self {
            steam_id: account.account.steam_id.clone(),
            name: account_name(account).to_owned(),
            label: account.account.label,
            status: account.snapshot.auth.status(),
        }
    }
}

fn dot(status: AuthStatus) -> Option<Slot> {
    Some(Slot::new(move || {
        view! { <AccountStatusDot status=status decorative=true /> }
    }))
}

fn all_accounts(entries: &[Entry]) -> SelectOption {
    let waiting = entries
        .iter()
        .filter(|entry| entry.status != AuthStatus::Ready);
    let attention = waiting.count();
    SelectOption {
        id: ALL_ACCOUNTS.to_owned(),
        label: ALL.to_owned(),
        hint: Some(all_summary(entries.len(), attention)),
        leading: dot(if attention == 0 {
            AuthStatus::Ready
        } else {
            AuthStatus::Connecting
        }),
        ..SelectOption::default()
    }
}

fn one_account(entry: &Entry) -> SelectOption {
    let status = auth_status_text(entry.status);
    SelectOption {
        id: entry.steam_id.clone(),
        label: entry.name.clone(),
        hint: Some(option_hint(entry.label.map(label_text), status)),
        leading: dot(entry.status),
        ..SelectOption::default()
    }
}

fn add_account() -> SelectOption {
    SelectOption {
        id: ADD_OPTION_ID.to_owned(),
        label: ADD.to_owned(),
        leading: Some(Slot::new(
            || view! { <Icon icon=&icons::PLUS size=ADD_ICON_SIZE /> },
        )),
        ..SelectOption::default()
    }
}

/// Every account and, with several, all of them together and adding another. With one account the
/// switch button is just an add button, so those entries only show beside others.
pub fn options(entries: &[Entry]) -> Vec<SelectOption> {
    let accounts = entries.iter().map(one_account);
    if entries.len() < 2 {
        return accounts.collect();
    }
    std::iter::once(all_accounts(entries))
        .chain(accounts)
        .chain([add_account()])
        .collect()
}
