//! The accounts the items can belong to, and the choice among them.

use crate::components::select::SelectOption;
use crate::state::AppState;
use gpui::SharedString;
use oi_core::accounts::account_names::{account_name, label_text};
use oi_core::accounts::types::AccountLabel;
use oi_core::copy::accounts::filter_label;
use oi_core::copy::items::ANY_ACCOUNT;
use std::collections::HashSet;

/// What the filters need to know about an account. It leaves out what changes while the account is
/// connected, so a push that only reports progress filters nothing again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownAccount {
    pub id: String,
    pub name: SharedString,
    pub label: Option<AccountLabel>,
}

/// Which accounts' items are shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AccountChoice {
    #[default]
    Any,
    Labelled(AccountLabel),
    One(String),
}

impl AccountChoice {
    /// The accounts it stands for; `None` for all of them.
    pub fn ids(&self, accounts: &[KnownAccount]) -> Option<HashSet<String>> {
        match self {
            Self::Any => None,
            Self::One(id) => Some(HashSet::from([id.clone()])),
            Self::Labelled(label) => {
                let accounts = accounts.iter();
                let labelled = accounts.filter(|account| account.label == Some(*label));
                Some(labelled.map(|account| account.id.clone()).collect())
            }
        }
    }
}

pub fn known_accounts(app: &AppState) -> Vec<KnownAccount> {
    let accounts = app.accounts().iter();
    let known = accounts.map(|account| KnownAccount {
        id: account.account.steam_id.clone(),
        name: account_name(account).to_owned().into(),
        label: account.account.label,
    });
    known.collect()
}

/// Any account, then the labels in use, then every account by itself.
pub fn account_options(accounts: &[KnownAccount]) -> Vec<SelectOption<AccountChoice>> {
    let labels = AccountLabel::ALL.iter().copied();
    let used = labels.filter(|label| {
        let mut accounts = accounts.iter();
        accounts.any(|account| account.label == Some(*label))
    });
    let labels = used.map(|label| {
        let words = filter_label(label_text(label));
        SelectOption::new(AccountChoice::Labelled(label), words)
    });
    let each = accounts.iter();
    let each = each.map(|account| {
        SelectOption::new(AccountChoice::One(account.id.clone()), account.name.clone())
    });
    std::iter::once(SelectOption::new(AccountChoice::Any, ANY_ACCOUNT))
        .chain(labels)
        .chain(each)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accounts() -> [KnownAccount; 3] {
        [
            ("1", "Main one", None),
            ("2", "Trader", Some(AccountLabel::Trade)),
            ("3", "Second trader", Some(AccountLabel::Trade)),
        ]
        .map(|(id, name, label)| KnownAccount {
            id: id.to_owned(),
            name: name.into(),
            label,
        })
    }

    #[test]
    fn offers_each_label_in_use_once_and_every_account() {
        let options = account_options(&accounts());
        let labels: Vec<_> = options.iter().map(|option| option.label.as_ref()).collect();
        assert_eq!(
            labels,
            [
                "Any account",
                "Label: Trade",
                "Main one",
                "Trader",
                "Second trader"
            ]
        );
    }

    #[test]
    fn a_label_stands_for_all_its_accounts() {
        let ids = |choice: AccountChoice| {
            let ids = choice.ids(&accounts())?;
            let mut ids: Vec<_> = ids.into_iter().collect();
            ids.sort();
            Some(ids.join(","))
        };
        assert_eq!(ids(AccountChoice::Any), None);
        let label = AccountChoice::Labelled(AccountLabel::Trade);
        assert_eq!(ids(label).as_deref(), Some("2,3"));
        let one = AccountChoice::One("1".to_owned());
        assert_eq!(ids(one).as_deref(), Some("1"));
        let unused = AccountChoice::Labelled(AccountLabel::Alt);
        assert_eq!(ids(unused).as_deref(), Some(""));
    }
}
