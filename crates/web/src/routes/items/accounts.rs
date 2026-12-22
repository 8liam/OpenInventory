use crate::client::{Scope, use_account_scope, use_app_snapshot, use_scoped_accounts};
use crate::components::select::SelectOption;
use leptos::prelude::*;
use oi_core::accounts::account_names::{account_name, account_text, label_text};
use oi_core::accounts::types::AccountLabel;
use oi_core::copy::{accounts as copy, items};
use oi_core::items::items_page_config::{ALL_FILTER, LABEL_FILTER_PREFIX};
use oi_core::storage::types::AccountState;
use std::collections::HashMap;

/// What the page needs to know about one account. Leaves out what changes while it is connected,
/// so a push that only reports progress filters nothing again.
#[derive(Clone, Debug, PartialEq)]
pub struct KnownAccount {
    pub name: String,
    /// Its name and label, which a search looks through too.
    pub text: String,
    pub label: Option<AccountLabel>,
}

/// The accounts the page's items can belong to.
#[derive(Clone, Copy)]
pub struct Accounts {
    pub all: Memo<bool>,
    pub known: Memo<HashMap<String, KnownAccount>>,
    pub names: Memo<HashMap<String, String>>,
    pub options: Memo<Vec<SelectOption>>,
}

fn options(scoped: &[AccountState]) -> Vec<SelectOption> {
    let option = |id: String, label: &str| SelectOption {
        id,
        label: label.to_owned(),
        ..SelectOption::default()
    };
    let labels = AccountLabel::ALL.iter().copied();
    let used = labels.filter(|label| {
        let mut accounts = scoped.iter();
        accounts.any(|account| account.account.label == Some(*label))
    });
    let labels = used.map(|label| {
        let id = format!("{LABEL_FILTER_PREFIX}{label}");
        option(id, &copy::filter_label(label_text(label)))
    });
    let accounts = scoped
        .iter()
        .map(|account| option(account.account.steam_id.clone(), account_name(account)));
    std::iter::once(option(ALL_FILTER.to_owned(), items::ANY_ACCOUNT))
        .chain(labels)
        .chain(accounts)
        .collect()
}

pub fn use_accounts() -> Accounts {
    let snapshot = use_app_snapshot();
    let scope = use_account_scope();
    let scoped = use_scoped_accounts();
    let known = Memo::new(move |_| {
        let snapshot = snapshot.read();
        let known = snapshot.accounts.iter().map(|account| {
            let known = KnownAccount {
                name: account_name(account).to_owned(),
                text: account_text(account),
                label: account.account.label,
            };
            (account.account.steam_id.clone(), known)
        });
        known.collect::<HashMap<_, _>>()
    });
    Accounts {
        all: Memo::new(move |_| *scope.read() == Some(Scope::All)),
        known,
        names: Memo::new(move |_| {
            let known = known.read();
            let names = known.iter();
            names
                .map(|(id, account)| (id.clone(), account.name.clone()))
                .collect()
        }),
        options: Memo::new(move |_| options(&scoped.read())),
    }
}
