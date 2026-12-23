use std::collections::HashSet;
use std::sync::Mutex;

use oi_core::storage::types::{AuthState, StorageSnapshot, StorageUnit, TransferState};
use tokio::sync::watch;

use crate::ItemId;
use crate::sync::lock;

/// A storage unit as the GC describes it, whether or not its contents are loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct UnitMeta {
    pub id: ItemId,
    pub name: String,
    pub item_count: u32,
}

struct State {
    auth: AuthState,
    units: Vec<UnitMeta>,
    loading_units: bool,
    transfer: TransferState,
    sync_error: Option<String>,
    revision: u64,
    loaded: HashSet<ItemId>,
}

/// Shared mutable state + pub/sub. Snapshots are tiny: item data is fetched on demand.
pub(super) struct SnapshotStore {
    state: Mutex<State>,
    /// Holds the revision. A receiver that falls behind sees only the latest, which is what
    /// keeps a burst (e.g. hundreds of GC item events) down to one broadcast.
    changes: watch::Sender<u64>,
}

impl SnapshotStore {
    pub(super) fn new(auth: AuthState) -> Self {
        Self {
            state: Mutex::new(State {
                auth,
                units: Vec::new(),
                loading_units: false,
                transfer: TransferState::Idle,
                sync_error: None,
                revision: 0,
                loaded: HashSet::new(),
            }),
            changes: watch::Sender::new(0),
        }
    }

    pub(super) fn subscribe(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }

    pub(super) fn snapshot(&self) -> StorageSnapshot {
        let state = lock(&self.state);
        StorageSnapshot {
            auth: state.auth.clone(),
            units: state
                .units
                .iter()
                .map(|unit| StorageUnit {
                    id: unit.id.to_string(),
                    name: unit.name.clone(),
                    item_count: unit.item_count,
                    loaded: state.loaded.contains(&unit.id),
                })
                .collect(),
            loading_units: state.loading_units,
            transfer: state.transfer.clone(),
            sync_error: state.sync_error.clone(),
            revision: state.revision,
        }
    }

    /// `change` says whether it changed anything.
    fn update(&self, change: impl FnOnce(&mut State) -> bool) {
        let mut state = lock(&self.state);
        if change(&mut state) {
            state.revision += 1;
            self.changes.send_replace(state.revision);
        }
    }

    fn change(&self, change: impl FnOnce(&mut State)) {
        self.update(|state| {
            change(state);
            true
        });
    }

    pub(super) fn touch(&self) {
        self.change(|_| {});
    }

    pub(super) fn set_auth(&self, auth: AuthState) {
        self.change(|state| state.auth = auth);
    }

    pub(super) fn units(&self) -> Vec<UnitMeta> {
        lock(&self.state).units.clone()
    }

    pub(super) fn unit(&self, id: ItemId) -> Option<UnitMeta> {
        let state = lock(&self.state);
        state.units.iter().find(|unit| unit.id == id).cloned()
    }

    pub(super) fn set_units(&self, units: Vec<UnitMeta>) {
        self.change(|state| {
            state
                .loaded
                .retain(|id| units.iter().any(|unit| unit.id == *id));
            state.units = units;
        });
    }

    pub(super) fn set_unit_count(&self, id: ItemId, item_count: u32) {
        self.change(|state| {
            for unit in state.units.iter_mut().filter(|unit| unit.id == id) {
                unit.item_count = item_count;
            }
        });
    }

    pub(super) fn mark_loaded(&self, id: ItemId) {
        self.change(|state| {
            state.loaded.insert(id);
        });
    }

    pub(super) fn is_transferring(&self) -> bool {
        matches!(lock(&self.state).transfer, TransferState::Running { .. })
    }

    pub(super) fn set_transfer(&self, transfer: TransferState) {
        self.change(|state| state.transfer = transfer);
    }

    /// Clears a finished transfer; leaves a running one alone.
    pub(super) fn dismiss_transfer(&self) {
        self.update(|state| {
            let finished = matches!(state.transfer, TransferState::Finished { .. });
            if finished {
                state.transfer = TransferState::Idle;
            }
            finished
        });
    }

    pub(super) fn set_sync_error(&self, error: Option<String>) {
        self.update(|state| {
            let changed = state.sync_error != error;
            state.sync_error = error;
            changed
        });
    }

    pub(super) fn set_loading_units(&self, loading: bool) {
        self.change(|state| state.loading_units = loading);
    }

    /// Back to nothing known about a signed-out account. The revision goes on.
    pub(super) fn reset(&self) {
        self.change(|state| {
            *state = State {
                auth: AuthState::SignedOut,
                units: Vec::new(),
                loading_units: false,
                transfer: TransferState::Idle,
                sync_error: None,
                revision: state.revision,
                loaded: HashSet::new(),
            };
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(id: u64, name: &str, item_count: u32) -> UnitMeta {
        UnitMeta {
            id: ItemId(id),
            name: name.into(),
            item_count,
        }
    }

    #[test]
    fn confirmed_transfer_hops_update_the_unit_counts_shown_in_storage_cards() {
        let store = SnapshotStore::new(AuthState::SignedOut);
        store.set_units(vec![unit(1, "Source", 100), unit(2, "Destination", 999)]);

        store.set_unit_count(ItemId(1), 99);
        store.set_unit_count(ItemId(2), 999); // second hop was rejected as full
        let counts: Vec<_> = store
            .snapshot()
            .units
            .iter()
            .map(|unit| unit.item_count)
            .collect();
        assert_eq!(counts, [99, 999]);
    }

    #[test]
    fn a_burst_of_touches_bumps_the_revision_each_time_and_wakes_subscribers_once() {
        let store = SnapshotStore::new(AuthState::SignedOut);
        let mut changes = store.subscribe();
        let before = store.snapshot().revision;
        store.touch();
        store.touch();
        assert_eq!(store.snapshot().revision, before + 2);
        assert!(changes.has_changed().unwrap());
        assert_eq!(*changes.borrow_and_update(), before + 2);
        assert!(!changes.has_changed().unwrap());
    }

    #[test]
    fn a_unit_that_comes_back_has_to_be_loaded_again() {
        let store = SnapshotStore::new(AuthState::SignedOut);
        store.set_units(vec![unit(1, "One", 1), unit(2, "Two", 1)]);
        store.mark_loaded(ItemId(1));
        store.mark_loaded(ItemId(2));
        store.set_units(vec![unit(2, "Two", 1)]);
        store.set_units(vec![unit(1, "One", 1), unit(2, "Two", 1)]);
        let loaded: Vec<_> = store
            .snapshot()
            .units
            .iter()
            .map(|unit| unit.loaded)
            .collect();
        assert_eq!(loaded, [false, true]);
    }

    #[test]
    fn an_unchanged_sync_error_is_no_news() {
        let store = SnapshotStore::new(AuthState::SignedOut);
        store.set_sync_error(Some("no".into()));
        let before = store.snapshot().revision;
        store.set_sync_error(Some("no".into()));
        assert_eq!(store.snapshot().revision, before);
    }

    #[test]
    fn resetting_forgets_everything_but_the_revision() {
        let store = SnapshotStore::new(AuthState::Idle);
        store.set_units(vec![unit(1, "One", 1)]);
        store.mark_loaded(ItemId(1));
        store.set_loading_units(true);
        store.set_sync_error(Some("no".into()));
        store.reset();
        assert_eq!(
            store.snapshot(),
            StorageSnapshot {
                auth: AuthState::SignedOut,
                units: vec![],
                loading_units: false,
                transfer: TransferState::Idle,
                sync_error: None,
                revision: 5,
            }
        );
    }
}
