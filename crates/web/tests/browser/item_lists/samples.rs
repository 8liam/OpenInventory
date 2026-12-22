//! The data of `tools/goldens/item-lists.cases.tsx`, and what the list tests share.

use crate::items::samples::{listed, view_of};
use crate::support::fixtures::{STEAM_ID_A, item};
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::ItemView;
use oi_web::components::item_table::ItemSelection;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub type Items = Vec<Arc<ListedItem>>;

/// The size the recorder gives everything it measures, without a scrollbar.
pub const CSS: &str = "
    .absolute { position: absolute; }
    .inset-x-0 { left: 0; right: 0; }
    .top-0 { top: 0; }
    .overflow-auto {
        overflow: auto; scrollbar-width: none; width: 1280px; height: 800px;
    }
    :has(> [data-card-index]) { box-sizing: border-box; height: 800px; }";

/// A sample under an id of its own, so several can share a list.
pub fn own_id(name: &str) -> Arc<ListedItem> {
    listed(ItemView {
        id: name.to_owned(),
        ..view_of(name)
    })
}

pub fn sample_items() -> Items {
    ["plain", "gem", "looseCharm", "activeTerminal"]
        .map(own_id)
        .to_vec()
}

pub fn names() -> Signal<HashMap<String, String>> {
    Signal::stored(HashMap::from([(STEAM_ID_A.to_owned(), "Alpha".to_owned())]))
}

/// The gem, picked for good.
pub fn gem_picked() -> ItemSelection {
    let key = own_id("gem").row_key().to_owned();
    ItemSelection {
        selected: Signal::stored(HashSet::from([key])),
        on_change: Callback::new(|_| ()),
    }
}

pub fn priced(id: &str, name: &str, price: Option<f64>) -> Arc<ListedItem> {
    listed(ItemView {
        id: id.to_owned(),
        name: name.to_owned(),
        price,
        ..item()
    })
}

/// A selection that works, and the signal behind it.
pub fn working_selection() -> (ItemSelection, RwSignal<HashSet<String>>) {
    let picked = RwSignal::new(HashSet::new());
    let selection = ItemSelection {
        selected: picked.into(),
        on_change: Callback::new(move |next| picked.set(next)),
    };
    (selection, picked)
}
