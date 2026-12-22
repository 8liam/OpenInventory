use super::config::{ICON_SIZE, NOT_PORTED};
use crate::assets::icons;
use crate::components::icon::icon;
use crate::components::select::{Leading, SelectOption};
use crate::components::status_dot::status_dot;
use crate::theme::colors;
use gpui::{App, prelude::*};
use oi_core::accounts::account_names::{account_name, auth_status_text, label_text};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::copy::accounts::{ADD, ALL, all_summary, option_hint};
use oi_core::storage::types::{AccountState, AuthStatus};
use std::rc::Rc;

/// What choosing an entry does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Shows an account by its id, or every one with `ALL_ACCOUNTS`.
    Show(String),
    Add,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub choice: Choice,
    pub label: String,
    pub hint: Option<String>,
    pub status: Option<AuthStatus>,
}

fn all_accounts(accounts: &[AccountState]) -> Entry {
    let waiting = accounts
        .iter()
        .filter(|account| account.snapshot.auth.status() != AuthStatus::Ready);
    let attention = waiting.count();
    Entry {
        choice: Choice::Show(ALL_ACCOUNTS.to_owned()),
        label: ALL.to_owned(),
        hint: Some(all_summary(accounts.len(), attention)),
        status: Some(if attention == 0 {
            AuthStatus::Ready
        } else {
            AuthStatus::Connecting
        }),
    }
}

fn one_account(account: &AccountState) -> Entry {
    let status = account.snapshot.auth.status();
    let label = account.account.label.map(label_text);
    Entry {
        choice: Choice::Show(account.account.steam_id.clone()),
        label: account_name(account).to_owned(),
        hint: Some(option_hint(label, auth_status_text(status))),
        status: Some(status),
    }
}

/// Every account and, with several, all of them together and adding another. With one account the
/// button beside its name adds another, so those entries only show beside others.
pub fn entries(accounts: &[AccountState]) -> Vec<Entry> {
    let each = accounts.iter().map(one_account);
    if accounts.len() < 2 {
        return each.collect();
    }
    let add = Entry {
        choice: Choice::Add,
        label: ADD.to_owned(),
        hint: None,
        status: None,
    };
    std::iter::once(all_accounts(accounts))
        .chain(each)
        .chain([add])
        .collect()
}

impl Entry {
    fn leading(&self) -> Leading {
        let status = self.status;
        Rc::new(move |cx: &App| match status {
            Some(status) => status_dot(status, cx).into_any_element(),
            None => icon(icons::PLUS, ICON_SIZE, colors(cx).foreground).into_any_element(),
        })
    }
}

impl From<Entry> for SelectOption<Choice> {
    fn from(entry: Entry) -> Self {
        let leading = Some(entry.leading());
        let is_ported = entry.choice != Choice::Add;
        let hint = if is_ported {
            entry.hint
        } else {
            Some(NOT_PORTED.to_owned())
        };
        Self {
            hint: hint.map(Into::into),
            leading,
            disabled: !is_ported,
            ..Self::new(entry.choice, entry.label)
        }
    }
}
