use crate::client::{Remote, RemoteStatus, use_stale_data};
use crate::signals::{depend_on, row_memo};
use leptos::prelude::*;
use oi_core::items::listed_inventory::{ListedInventory, keep_unchanged};
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::types::{StorageSnapshot, StorageUnit};
use std::collections::HashMap;
use std::sync::Arc;

type Items = Vec<Arc<ListedItem>>;

/// A response and the revision that was current when it came in.
#[derive(Clone)]
struct Arrival {
    response: Option<Arc<ListedInventory>>,
    revision: u64,
}

impl Arrival {
    fn is_of(&self, response: Option<&Arc<ListedInventory>>) -> bool {
        match (&self.response, response) {
            (Some(own), Some(other)) => Arc::ptr_eq(own, other),
            (None, None) => true,
            _ => false,
        }
    }
}

impl PartialEq for Arrival {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision && self.is_of(other.response.as_ref())
    }
}

/// The units and what is in them.
#[derive(Clone, Copy)]
pub struct Units {
    pub all: Memo<Vec<StorageUnit>>,
    pub items: Memo<Items>,
    /// The items by the place they are in.
    by_place: Memo<Arc<HashMap<String, Items>>>,
    loading: Memo<bool>,
    outdated: Memo<bool>,
    snapshot: Memo<StorageSnapshot>,
}

pub fn use_units(snapshot: Memo<StorageSnapshot>, data: Remote<ListedInventory>) -> Units {
    let (response, status) = (data.ready(), data.status());
    let items = row_memo(move |before| {
        let response = response.get();
        response.map_or_else(Vec::new, |response| keep_unchanged(&response.items, before))
    });
    let by_place = Memo::new(move |_| {
        let mut places: HashMap<String, Items> = HashMap::new();
        for item in items.read().iter() {
            match places.get_mut(&item.location_id) {
                Some(place) => place.push(Arc::clone(item)),
                None => {
                    places.insert(item.location_id.clone(), vec![Arc::clone(item)]);
                }
            }
        }
        Arc::new(places)
    });
    let revision = Memo::new(move |_| snapshot.read().revision);
    let arrival = Memo::new(move |before: Option<&Arrival>| {
        let response = response.get();
        match before {
            Some(before) if before.is_of(response.as_ref()) => before.clone(),
            _ => Arrival {
                response,
                revision: revision.get_untracked(),
            },
        }
    });
    // Memos only run when read, and this one has to notice the revision of the moment.
    Effect::new(move |_| depend_on(&arrival));
    // A failed refetch keeps the old response, so it must end the wait too (the banner offers
    // Retry).
    let stale = use_stale_data();
    let outdated = Memo::new(move |_| {
        arrival.read().revision != revision.get() && stale.read().stale_loads.is_empty()
    });
    Units {
        all: Memo::new(move |_| snapshot.read().units.clone()),
        items,
        by_place,
        loading: Memo::new(move |_| status.get() == RemoteStatus::Loading),
        outdated,
        snapshot,
    }
}

impl Units {
    pub fn items_in(self, unit_id: &str) -> Items {
        self.by_place
            .read()
            .get(unit_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Whether what is in the unit is still to come. A unit the GC has not handed over yet counts
    /// as loading only while units are actually loading. A loaded unit that reports items we do
    /// not have is waiting for the refetch, but only while the response on screen predates the
    /// latest push. A newer one that is still empty is the answer (the GC can time out and hand
    /// over nothing).
    pub fn is_pending(self, unit: &StorageUnit) -> bool {
        self.loading.get()
            || (!unit.loaded && self.snapshot.read().loading_units)
            || (unit.loaded
                && unit.item_count > 0
                && self.outdated.get()
                && !self.by_place.read().contains_key(&unit.id))
    }
}
