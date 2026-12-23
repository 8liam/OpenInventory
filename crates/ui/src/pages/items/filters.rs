use super::accounts::{AccountChoice, KnownAccount, account_options};
use super::options::{location_options, still_offered, type_options};
use crate::components::item_collection::{ItemFilter, Place};
use crate::components::select::SelectOption;
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::js_text::js_trim;
use std::rc::Rc;
use std::sync::Arc;

type Options<T> = Rc<[SelectOption<T>]>;

/// What the user filters by, and what the pickers offer.
#[derive(Default)]
pub struct Filters {
    pub query: String,
    pub highlights_only: bool,
    account_pick: AccountChoice,
    location_pick: Option<Place>,
    type_pick: Option<String>,
    /// Everything there is to filter.
    items: Vec<Arc<ListedItem>>,
    accounts: Vec<KnownAccount>,
    /// Whether items of every account are in view, so that there is a choice between them.
    is_all: bool,
    pub account_options: Options<AccountChoice>,
    pub location_options: Options<Option<Place>>,
    pub type_options: Options<Option<String>>,
}

impl Filters {
    /// Nothing but a search, which the link to the page may have brought.
    pub fn searching(query: &str) -> Self {
        Self {
            query: query.to_owned(),
            ..Self::default()
        }
    }

    pub fn account(&self) -> AccountChoice {
        if self.is_all {
            still_offered(&self.account_pick, &self.account_options)
        } else {
            AccountChoice::Any
        }
    }

    pub fn location(&self) -> Option<Place> {
        still_offered(&self.location_pick, &self.location_options)
    }

    pub fn kind(&self) -> Option<String> {
        still_offered(&self.type_pick, &self.type_options)
    }

    /// Another account has other places, so the location starts over.
    pub fn pick_account(&mut self, account: AccountChoice) {
        self.account_pick = account;
        self.location_pick = None;
        self.count();
    }

    pub fn pick_location(&mut self, location: Option<Place>) {
        self.location_pick = location;
    }

    pub fn pick_type(&mut self, kind: Option<String>) {
        self.type_pick = kind;
    }

    pub fn clear(&mut self) {
        self.query.clear();
        self.type_pick = None;
        self.highlights_only = false;
        self.pick_account(AccountChoice::Any);
    }

    /// Takes the accounts there are now. Returns whether that changed anything.
    pub fn set_accounts(&mut self, accounts: Vec<KnownAccount>, is_all: bool) -> bool {
        if accounts == self.accounts && is_all == self.is_all {
            return false;
        }
        self.account_options = account_options(&accounts).into();
        self.accounts = accounts;
        self.is_all = is_all;
        self.count();
        true
    }

    pub fn set_items(&mut self, items: Vec<Arc<ListedItem>>) {
        self.items = items;
        self.count();
    }

    /// Counts what the pickers offer. The account narrows the items first, so that the counts match
    /// what is shown.
    fn count(&mut self) {
        let ids = self.account().ids(&self.accounts);
        let of_account = |item: &&Arc<ListedItem>| {
            let ids = ids.as_ref();
            ids.is_none_or(|ids| ids.contains(&item.account_id))
        };
        let items: Vec<_> = self.items.iter().filter(of_account).collect();
        let owners = self.is_all.then_some(self.accounts.as_slice());
        self.location_options = location_options(&items, owners).into();
        self.type_options = type_options(&items).into();
    }

    /// What the list shows.
    pub fn filter(&self) -> ItemFilter {
        ItemFilter {
            query: self.query.clone(),
            accounts: self.account().ids(&self.accounts),
            place: self.location(),
            category: self.kind(),
            highlights_only: self.highlights_only,
        }
    }

    /// Whether anything is filtered at all.
    pub fn is_active(&self) -> bool {
        !js_trim(&self.query).is_empty()
            || self.highlights_only
            || self.account() != AccountChoice::Any
            || self.location().is_some()
            || self.kind().is_some()
    }
}
