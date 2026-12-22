//! Failed refreshes and dropped live streams, kept apart from the snapshot so only the banner
//! follows them. Pages keep showing their last good data meanwhile.

use crate::dom::Id;
use leptos::prelude::*;
use std::sync::LazyLock;

/// A refresh that failed while its earlier data stays on screen.
#[derive(Clone, Debug)]
pub struct StaleLoad {
    key: Id,
    pub message: String,
    /// When the data on screen arrived (epoch ms).
    pub last_success_at: i64,
    /// Fetches again at once without blanking what is on screen.
    pub refresh: Callback<()>,
}

impl StaleLoad {
    pub(super) fn new(
        key: Id,
        message: String,
        last_success_at: i64,
        refresh: Callback<()>,
    ) -> Self {
        Self {
            key,
            message,
            last_success_at,
            refresh,
        }
    }
}

/// Whether anything on screen is older than it should be, and since when.
#[derive(Clone, Debug, Default)]
pub struct StaleData {
    /// The live stream dropped after data arrived.
    pub reconnecting: bool,
    /// When the live stream last delivered (epoch ms).
    pub last_snapshot_at: Option<i64>,
    pub stale_loads: Vec<StaleLoad>,
}

static STALE_DATA: LazyLock<ArcRwSignal<StaleData>> =
    LazyLock::new(|| ArcRwSignal::new(StaleData::default()));

pub fn use_stale_data() -> Signal<StaleData> {
    STALE_DATA.clone().into()
}

pub(super) fn mark_stale(load: StaleLoad) {
    STALE_DATA.update(|stale| {
        match stale
            .stale_loads
            .iter_mut()
            .find(|known| known.key == load.key)
        {
            Some(known) => *known = load,
            None => stale.stale_loads.push(load),
        }
    });
}

/// `key` loaded fresh data again (or went away), so it no longer counts as stale.
pub(super) fn clear_stale(key: Id) {
    STALE_DATA.maybe_update(|stale| {
        let before = stale.stale_loads.len();
        stale.stale_loads.retain(|load| load.key != key);
        stale.stale_loads.len() != before
    });
}

pub(super) fn set_stream_state(reconnecting: bool, last_snapshot_at: Option<i64>) {
    STALE_DATA.maybe_update(|stale| {
        let differs =
            stale.reconnecting != reconnecting || stale.last_snapshot_at != last_snapshot_at;
        stale.reconnecting = reconnecting;
        stale.last_snapshot_at = last_snapshot_at;
        differs
    });
}

pub(super) fn forget() {
    STALE_DATA.set(StaleData::default());
}
