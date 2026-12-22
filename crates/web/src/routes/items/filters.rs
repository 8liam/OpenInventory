use super::accounts::{Accounts, KnownAccount};
use super::options::{location_options, place_of, type_options};
use crate::components::select::SelectOption;
use crate::signals::{deferred, row_memo};
use crate::stores::float_threshold;
use leptos::prelude::*;
use oi_core::accounts::types::AccountLabel;
use oi_core::items::item_search::SearchQuery;
use oi_core::items::items_page_config::{ALL_FILTER, LABEL_FILTER_PREFIX};
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::js_text::js_trim;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

type Items = Vec<Arc<ListedItem>>;

/// What the user filters by. Each picker's choice stands only while it is one of the options, so
/// a stale one never empties the page.
#[derive(Clone, Copy)]
pub struct Filters {
    /// The search as typed.
    pub query: RwSignal<String>,
    pub highlights_only: RwSignal<bool>,
    account_pick: RwSignal<String>,
    location_pick: RwSignal<String>,
    type_pick: RwSignal<String>,
    pub account: Memo<String>,
    pub location: Memo<String>,
    pub kind: Memo<String>,
    pub location_options: Memo<Vec<SelectOption>>,
    pub type_options: Memo<Vec<SelectOption>>,
    /// The items that pass.
    pub rows: Memo<Items>,
    /// Whether anything is filtered at all.
    pub active: Memo<bool>,
}

fn valid(pick: &str, options: &[SelectOption]) -> String {
    let known = options.iter().any(|option| option.id == pick);
    if known { pick } else { ALL_FILTER }.to_owned()
}

/// The account filter: one account, or every account with a label.
fn in_account(items: &Items, filter: &str, known: &HashMap<String, KnownAccount>) -> Items {
    if filter == ALL_FILTER {
        return items.clone();
    }
    let label = filter.strip_prefix(LABEL_FILTER_PREFIX);
    let label = label.and_then(AccountLabel::parse);
    let accounts: HashSet<&str> = match label {
        Some(label) => {
            let labelled = known.iter();
            let labelled = labelled.filter(|(_, account)| account.label == Some(label));
            labelled.map(|(id, _)| id.as_str()).collect()
        }
        None => HashSet::from([filter]),
    };
    let items = items.iter();
    let items = items.filter(|item| accounts.contains(item.account_id.as_str()));
    items.cloned().collect()
}

pub fn use_filters(items: Memo<Items>, accounts: Accounts, linked_query: Memo<String>) -> Filters {
    let all_filter = || RwSignal::new(ALL_FILTER.to_owned());
    let query = RwSignal::new(linked_query.get_untracked());
    let highlights_only = RwSignal::new(false);
    let (account_pick, location_pick, type_pick) = (all_filter(), all_filter(), all_filter());

    // A new link (or back/forward) replaces what was typed; typing never rewrites the URL.
    Effect::new(move |before: Option<String>| {
        let linked = linked_query.get();
        if before.is_some_and(|before| before != linked) {
            query.set(linked.clone());
        }
        linked
    });

    let account = Memo::new(move |_| {
        if accounts.all.get() {
            valid(&account_pick.read(), &accounts.options.read())
        } else {
            ALL_FILTER.to_owned()
        }
    });
    // The account narrows the rows first, so the counts by location and type match what is shown.
    let in_account =
        row_memo(move |_| in_account(&items.read(), &account.read(), &accounts.known.read()));
    let location_options = Memo::new(move |_| {
        let known = accounts.all.get().then(|| accounts.known.read());
        location_options(&in_account.read(), known.as_deref())
    });
    let type_options = Memo::new(move |_| type_options(&in_account.read()));
    let location = Memo::new(move |_| valid(&location_pick.read(), &location_options.read()));
    let kind = Memo::new(move |_| valid(&type_pick.read(), &type_options.read()));
    let search: Signal<String> = deferred(query.into());

    let rows = row_memo(move |_| {
        let (location, kind) = (location.read(), kind.read());
        let place = place_of(&location);
        let highlights_only = highlights_only.get();
        let threshold = float_threshold();
        let query = SearchQuery::new(&search.read());
        // An account's name and label are looked through once, not for every item it holds.
        let known = accounts.known.read();
        let named: HashSet<&str> = known
            .iter()
            .filter(|(_, account)| query.is_in(&account.text))
            .map(|(id, _)| id.as_str())
            .collect();
        let passes = |item: &&Arc<ListedItem>| {
            place.is_none_or(|(account, location)| {
                item.location_id == location && item.account_id == account
            }) && (*kind == ALL_FILTER || item.category == *kind)
                && (!highlights_only || !item.highlights(threshold).reasons.is_empty())
                && (named.contains(item.account_id.as_str())
                    || item.search_text().matches(&query, None))
        };
        in_account.read().iter().filter(passes).cloned().collect()
    });
    let active = Memo::new(move |_| {
        !js_trim(&search.read()).is_empty()
            || highlights_only.get()
            || [account, location, kind]
                .iter()
                .any(|filter| *filter.read() != ALL_FILTER)
    });
    Filters {
        query,
        highlights_only,
        account_pick,
        location_pick,
        type_pick,
        account,
        location,
        kind,
        location_options,
        type_options,
        rows,
        active,
    }
}

impl Filters {
    /// Another account has other places, so the location starts over.
    pub fn pick_account(self, id: String) {
        self.account_pick.set(id);
        self.location_pick.set(ALL_FILTER.to_owned());
    }

    pub fn pick_location(self, id: String) {
        self.location_pick.set(id);
    }

    pub fn pick_type(self, id: String) {
        self.type_pick.set(id);
    }

    pub fn clear(self) {
        self.query.set(String::new());
        self.pick_account(ALL_FILTER.to_owned());
        self.pick_type(ALL_FILTER.to_owned());
        self.highlights_only.set(false);
    }
}
