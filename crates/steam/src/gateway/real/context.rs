//! What an account's actor, its tasks and the gateway handle share.

use std::collections::{HashMap, HashSet};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use oi_core::storage::gc_config::item_def;
use oi_core::storage::types::AuthState;
use tokio::sync::watch;

use super::super::snapshot_store::SnapshotStore;
use super::{NameOf, NowMs, RealGatewayOptions, UnitContents};
use crate::accounts::{AccountStore, SessionFile, StoreError, login_cooldown_key};
use crate::blocking;
use crate::item_ids::is_placeholder;
use crate::net::CmConnector;
use crate::sync::lock;
use crate::{GcItem, ItemId, SteamClient, WebCookies};

pub(super) type Items = Arc<[Arc<GcItem>]>;

/// The contents of a unit, and the count Steam gave for it when they were read.
#[derive(Clone)]
struct LoadedUnit {
    item_count: u32,
    items: Items,
}

/// The connection in use, from the start of the logon until it is torn down.
pub(super) struct Live {
    pub client: SteamClient,
    /// True once the inventory has been read from the GC on this connection.
    synced: AtomicBool,
    /// What we last asked for. The client may not have got to it yet, and then still reports the
    /// session that is about to end.
    playing: AtomicBool,
    /// The persona name is what Steam shows to friends; the login name stays server-side.
    display_name: Mutex<Option<String>>,
    /// Steam Community cookies; refreshed on demand.
    cookies: Mutex<Option<WebCookies>>,
    /// Terminals that were asked for an offer, until the GC has said what is in them. Whether it
    /// acted on the message is not known before that.
    unanswered_offers: Mutex<HashSet<ItemId>>,
}

impl Live {
    pub(super) fn new(client: SteamClient, display_name: Option<String>) -> Self {
        Self {
            client,
            synced: AtomicBool::new(false),
            playing: AtomicBool::new(false),
            display_name: Mutex::new(display_name),
            cookies: Mutex::default(),
            unanswered_offers: Mutex::default(),
        }
    }

    pub(super) fn is_synced(&self) -> bool {
        self.synced.load(Ordering::Acquire)
    }

    pub(super) fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Acquire)
    }

    /// Whether a message to the GC would arrive.
    pub(super) fn has_session(&self) -> bool {
        self.is_playing() && self.client.has_gc_session()
    }

    /// Claims "playing CS2", which opens a GC session. It fails while Steam is logging on again.
    pub(super) fn play(&self) {
        self.playing.store(true, Ordering::Release);
        let _ = self.client.play_cs2();
    }

    /// Tells Steam we're no longer playing CS2, which ends the GC session.
    pub(super) fn release(&self) {
        self.playing.store(false, Ordering::Release);
        // Logged off already, then there is nothing to release.
        let _ = self.client.stop_playing();
    }

    pub(super) fn set_display_name(&self, name: String) {
        *lock(&self.display_name) = Some(name);
    }

    pub(super) fn ready(&self) -> AuthState {
        AuthState::Ready {
            display_name: lock(&self.display_name).clone(),
        }
    }

    pub(super) fn cookies(&self) -> Option<WebCookies> {
        lock(&self.cookies).clone()
    }

    pub(super) fn keep_cookies(&self, cookies: WebCookies) {
        *lock(&self.cookies) = Some(cookies);
    }

    /// Notes that `terminal` is about to be asked for an offer. False when it has been already and
    /// the GC has not answered.
    pub(super) fn begin_offer(&self, terminal: ItemId) -> bool {
        lock(&self.unanswered_offers).insert(terminal);
        true
    }

    /// The GC has said what is in `terminal`.
    pub(super) fn settle_offer(&self, terminal: ItemId) {
        lock(&self.unanswered_offers).remove(&terminal);
    }

    /// The GC has sent the whole inventory, so what we know of every Terminal is up to date.
    pub(super) fn settle_offers(&self) {
        lock(&self.unanswered_offers).clear();
    }
}

pub(super) struct Context {
    pub steam_id: String,
    pub connector: Arc<dyn CmConnector>,
    pub session_file: SessionFile,
    pub name_of: NameOf,
    pub now: NowMs,
    pub snapshot: SnapshotStore,
    store: Arc<dyn AccountStore>,
    live: Mutex<Option<Arc<Live>>>,
    contents: Mutex<HashMap<ItemId, LoadedUnit>>,
    transfer_cancelled: AtomicBool,
    ready: watch::Sender<u64>,
}

impl Context {
    pub(super) fn new(options: RealGatewayOptions) -> Self {
        Self {
            steam_id: options.session.steam_id,
            connector: options.connector,
            session_file: options.session_file,
            name_of: options.name_of,
            now: options.now,
            snapshot: SnapshotStore::new(AuthState::Idle),
            store: options.store,
            live: Mutex::default(),
            contents: Mutex::default(),
            transfer_cancelled: AtomicBool::new(false),
            ready: watch::Sender::new(0),
        }
    }

    pub(super) fn live(&self) -> Option<Arc<Live>> {
        lock(&self.live).clone()
    }

    pub(super) fn set_live(&self, live: Option<Arc<Live>>) {
        *lock(&self.live) = live;
    }

    pub(super) fn subscribe_ready(&self) -> watch::Receiver<u64> {
        self.ready.subscribe()
    }

    /// The first inventory of a connection is what flips the account to ready.
    pub(super) fn mark_ready(&self, live: &Live) {
        live.synced.store(true, Ordering::Release);
        self.snapshot.set_auth(live.ready());
        self.ready.send_modify(|count| *count += 1);
    }

    pub(super) fn cancel_transfer(&self) {
        self.transfer_cancelled.store(true, Ordering::Release);
    }

    /// A new transfer starts out not cancelled.
    pub(super) fn allow_transfer(&self) {
        self.transfer_cancelled.store(false, Ordering::Release);
    }

    pub(super) fn is_transfer_cancelled(&self) -> bool {
        self.transfer_cancelled.load(Ordering::Acquire)
    }

    /// Items you actually hold outside storage units: no units, no unit contents, no GC
    /// placeholders.
    pub(super) fn loose_inventory(&self) -> Vec<Arc<GcItem>> {
        let mut items = self
            .live()
            .map(|live| live.client.inventory())
            .unwrap_or_default();
        items.retain(|item| {
            item.def_index != item_def::STORAGE_UNIT
                && item.casket_id.is_none()
                && !is_placeholder(item.id)
        });
        items
    }

    pub(super) fn contents_of(&self, unit: ItemId) -> Option<Items> {
        let contents = lock(&self.contents);
        contents.get(&unit).map(|unit| Arc::clone(&unit.items))
    }

    /// Whether we have the contents the unit had when Steam last gave this count.
    pub(super) fn has_contents(&self, unit: ItemId, item_count: u32) -> bool {
        let contents = lock(&self.contents);
        contents
            .get(&unit)
            .is_some_and(|loaded| loaded.item_count == item_count)
    }

    pub(super) fn forget_contents(&self) {
        lock(&self.contents).clear();
    }

    pub(super) fn loaded_units(&self) -> Vec<UnitContents> {
        let units = self.snapshot.units();
        let loaded = units.into_iter().filter_map(|unit| {
            Some(UnitContents {
                items: self.contents_of(unit.id)?,
                id: unit.id.to_string(),
                name: unit.name,
            })
        });
        loaded.collect()
    }

    /// Runs a query that the app can do without: its failure is logged and gives `None`.
    pub(super) async fn query<T: Send + 'static>(
        &self,
        query: impl FnOnce(&dyn AccountStore, &str) -> Result<T, StoreError> + Send + 'static,
    ) -> Option<T> {
        self.require(query)
            .await
            .inspect_err(|error| tracing::warn!(%error, "a storage query failed"))
            .ok()
    }

    pub(super) async fn require<T: Send + 'static>(
        &self,
        query: impl FnOnce(&dyn AccountStore, &str) -> Result<T, StoreError> + Send + 'static,
    ) -> Result<T, StoreError> {
        let store = Arc::clone(&self.store);
        let steam_id = self.steam_id.clone();
        blocking::run(move || query(&*store, &steam_id)).await?
    }

    /// When Steam accepts a login again after a throttle, in milliseconds. 0 when it does now.
    pub(super) async fn cooldown_until(&self) -> i64 {
        self.query(|store, steam_id| store.cached_stale(&login_cooldown_key(steam_id)))
            .await
            .flatten()
            .and_then(|until| until.parse().ok())
            .unwrap_or(0)
    }

    pub(super) async fn remember_cooldown(&self, until: i64) {
        self.query(move |store, steam_id| {
            store.set_cached(&login_cooldown_key(steam_id), &until.to_string())
        })
        .await;
    }

    pub(super) async fn clear_session(&self) -> io::Result<()> {
        let file = self.session_file.clone();
        blocking::run(move || file.clear())
            .await
            .map_err(io::Error::other)?
    }

    /// Keeps what was just read from a unit, in memory and in the store.
    pub(super) async fn keep_unit(&self, unit: ItemId, item_count: u32, items: Items) {
        let loaded = LoadedUnit { item_count, items };
        lock(&self.contents).insert(unit, loaded.clone());
        self.query(move |store, steam_id| {
            store.save_unit(steam_id, &unit.to_string(), item_count, &loaded.items)
        })
        .await;
        self.snapshot.mark_loaded(unit);
    }

    /// Shows the units stored by an earlier run, until the GC is asked about them.
    pub(super) async fn restore_units(&self) {
        let stored = self
            .query(|store, steam_id| store.load_units(steam_id))
            .await;
        for unit in stored.unwrap_or_default() {
            let Ok(id) = unit.unit_id.parse() else {
                continue;
            };
            let loaded = LoadedUnit {
                item_count: unit.item_count,
                items: unit.items.into(),
            };
            lock(&self.contents).insert(id, loaded);
            self.snapshot.mark_loaded(id);
        }
    }
}
