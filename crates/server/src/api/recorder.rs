//! Records what each account is worth, so the dashboard can chart it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use oi_steam::gateway::StorageGateway;
use tokio::task::{AbortHandle, JoinSet};
use tokio::time::{Instant, MissedTickBehavior, interval_at, sleep};

use super::app::{App, holdings_of};
use super::failure::ApiFailure;
use super::query::PriceScope;
use crate::blocking;
use crate::clock::millis;
use crate::config::server_limits::{SNAPSHOT_INITIAL_DELAY, SNAPSHOT_INTERVAL};
use crate::dashboard::summarize_value;
use crate::db::{DbError, SnapshotKey, ValueSnapshot};
use crate::prices::PriceBook;
use crate::sync::lock;

impl App {
    fn is_value_due(&self, key: SnapshotKey<'_>) -> Result<bool, DbError> {
        let last = self.db.last_snapshot_at(key)?;
        Ok(last.is_none_or(|last| self.clock.now_ms() - last >= millis(SNAPSHOT_INTERVAL)))
    }

    /// Stores the account's value, at most once per interval. Blocks.
    pub(super) fn record_value(
        &self,
        gateway: &dyn StorageGateway,
        scope: &PriceScope,
        book: &Arc<PriceBook>,
    ) -> Result<(), DbError> {
        let _guard = lock(&self.recording);
        let currency = scope.history_key();
        let key = SnapshotKey {
            steam_id: gateway.steam_id(),
            currency: &currency,
        };
        if !self.is_value_due(key)? {
            return Ok(());
        }
        let snapshot = gateway.snapshot();
        if snapshot.loading_units || snapshot.units.iter().any(|unit| !unit.loaded) {
            // Partial storage data would record a false dip.
            return Ok(());
        }
        let request = self.collect_request(book, scope);
        let items = self.collected.collect(holdings_of(gateway), &request)?;
        if items.is_empty() {
            return Ok(());
        }
        let value = summarize_value(items.iter().map(|item| &item.view));
        self.db.add_snapshot(
            key,
            &ValueSnapshot {
                taken_at: self.clock.now_ms(),
                total_value: value.total_value,
                inventory_value: value.inventory_value,
                storage_value: value.storage_value,
                item_count: u32::try_from(items.len()).unwrap_or(u32::MAX),
            },
        )
    }
}

type Connected = Mutex<HashMap<String, Weak<dyn StorageGateway>>>;

/// Records history even when nobody has the dashboard open. Stops when dropped.
pub(super) struct Recorder(AbortHandle);

impl Drop for Recorder {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl Recorder {
    /// Call it before the first account connects, or that account is missed.
    pub(super) fn start(app: &Arc<App>) -> Self {
        let mut ready = app.accounts.subscribe_ready();
        let app = Arc::clone(app);
        let task = tokio::spawn(async move {
            // An account's gateway is replaced when it signs in again, and must not be kept
            // alive by this.
            let connected = Arc::new(Connected::default());
            let mut timers = JoinSet::new();
            while let Some(account) = ready.recv().await {
                let gateway = Arc::downgrade(&account.gateway);
                let known = lock(&connected).insert(account.steam_id.clone(), gateway);
                // An account gets ready again on every reconnect, but has one timer.
                if known.is_none() {
                    let (app, connected) = (Arc::clone(&app), Arc::clone(&connected));
                    timers.spawn(record_hourly(app, connected, account.steam_id));
                }
            }
        });
        Self(task.abort_handle())
    }
}

async fn record_hourly(app: Arc<App>, connected: Arc<Connected>, steam_id: String) {
    let mut hourly = interval_at(Instant::now() + SNAPSHOT_INTERVAL, SNAPSHOT_INTERVAL);
    hourly.set_missed_tick_behavior(MissedTickBehavior::Skip);
    sleep(SNAPSHOT_INITIAL_DELAY).await;
    loop {
        let gateway = lock(&connected).get(&steam_id).and_then(Weak::upgrade);
        if let Some(gateway) = gateway
            && let Err(error) = record_all(&app, &gateway).await
        {
            tracing::warn!(%error, "an account's value could not be recorded");
        }
        hourly.tick().await;
    }
}

/// Records the account's value in every scope that is due. One scope without prices does not
/// hold up the others.
async fn record_all(app: &Arc<App>, gateway: &Arc<dyn StorageGateway>) -> Result<(), ApiFailure> {
    let due = {
        let (app, steam_id) = (Arc::clone(app), gateway.steam_id().to_owned());
        blocking::run(move || {
            let mut due = Vec::new();
            for scope in app.scopes.list()? {
                let currency = scope.history_key();
                let key = SnapshotKey {
                    steam_id: &steam_id,
                    currency: &currency,
                };
                if app.is_value_due(key)? {
                    due.push(scope);
                }
            }
            Ok::<_, DbError>(due)
        })
        .await??
    };
    for scope in due {
        let book = match app.load_prices(&scope, false).await {
            Ok(book) => book,
            Err(error) => {
                tracing::warn!(%error, %scope, "a value could not be recorded");
                continue;
            }
        };
        let (app, gateway) = (Arc::clone(app), Arc::clone(gateway));
        blocking::run(move || app.record_value(&*gateway, &scope, &book)).await??;
    }
    Ok(())
}
