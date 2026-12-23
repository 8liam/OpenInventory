use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use oi_core::organiser::types::{PlanRequest, PlanRequestStep};
use oi_core::storage::types::{AuthState, StorageSnapshot, TransferRequest, TransferState};
use oi_steam::accounts::{SavedSession, SessionFile, SessionStore};
use oi_steam::gateway::{NowMs, RealGateway, RealGatewayOptions, StorageGateway, UserFacingError};
use tempfile::TempDir;
use tokio::time::{Instant, sleep, timeout};

use crate::coordinator::Coordinator;
use crate::fake_steam::FakeSteam;
use crate::goldens::RECORDED;
use crate::items::Item;
use crate::memory_store::MemoryStore;

/// Longer than anything the gateway waits for. Time is paused, so it costs nothing.
const PATIENCE: Duration = Duration::from_secs(3600);
/// The clock when a test starts, in milliseconds since 1970.
pub const START_MS: i64 = 1_700_000_000_000;

pub fn session() -> SavedSession {
    SavedSession {
        refresh_token: RECORDED.refresh_token.clone(),
        account_name: "liam".into(),
        steam_id: RECORDED.steam_id.clone(),
        display_name: None,
    }
}

/// Follows the paused time of the test.
pub fn clock() -> NowMs {
    let start = Instant::now();
    Arc::new(move || START_MS + i64::try_from(start.elapsed().as_millis()).unwrap())
}

/// An account whose login is saved, and everything around it.
pub struct World {
    pub steam: Arc<FakeSteam>,
    pub gc: Coordinator,
    pub store: Arc<MemoryStore>,
    pub gateway: Arc<RealGateway>,
    pub file: SessionFile,
    clock: NowMs,
    pub dir: TempDir,
}

impl World {
    /// Nothing has asked for the account yet.
    pub fn new(items: Vec<Item>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let sessions = SessionStore::new(dir.path().to_owned());
        let file = sessions.for_account(&RECORDED.steam_id).unwrap();
        file.save(&session()).unwrap();
        let (steam, gc) = Coordinator::start(items);
        let store = Arc::new(MemoryStore::default());
        let clock = clock();
        Self {
            gateway: gateway(&steam, &store, &file, &clock, session()),
            steam,
            gc,
            store,
            file,
            clock,
            dir,
        }
    }

    /// Connected and synced, with everything asked for until then forgotten.
    pub async fn ready(items: Vec<Item>) -> Self {
        let world = Self::new(items);
        world.gateway.ensure_connected();
        world.synced().await;
        world.gc.take_log();
        world
    }

    /// The app starts again on the same data. The old gateway is gone first.
    pub async fn restart(&mut self) {
        self.gateway.disconnect().await;
        let session = self.file.load().unwrap();
        self.gateway = gateway(&self.steam, &self.store, &self.file, &self.clock, session);
    }

    #[track_caller]
    pub fn until(
        &self,
        done: impl Fn(&StorageSnapshot) -> bool,
    ) -> impl Future<Output = StorageSnapshot> {
        let caller = std::panic::Location::caller();
        let gateway = Arc::clone(&self.gateway);
        async move {
            let mut changes = gateway.subscribe();
            let waiting = async {
                loop {
                    let snapshot = gateway.snapshot();
                    if done(&snapshot) {
                        return snapshot;
                    }
                    changes.changed().await.unwrap();
                }
            };
            let Ok(snapshot) = timeout(PATIENCE, waiting).await else {
                panic!("{caller}: stuck at {:#?}", gateway.snapshot())
            };
            snapshot
        }
    }

    /// Ready, and done reading storage units.
    pub async fn synced(&self) -> StorageSnapshot {
        self.until(|snapshot| {
            let loaded = snapshot.units.iter().all(|unit| unit.loaded);
            is_ready(snapshot) && loaded && !snapshot.loading_units
        })
        .await
    }

    pub async fn finished(&self) -> TransferState {
        self.until(|snapshot| matches!(snapshot.transfer, TransferState::Finished { .. }))
            .await
            .transfer
    }

    pub fn detail(&self) -> Option<String> {
        match self.gateway.snapshot().auth {
            AuthState::Connecting { detail } => Some(detail),
            _ => None,
        }
    }

    pub async fn until_detail(&self, wanted: &str) {
        let wanted = wanted.to_owned();
        self.until(move |snapshot| {
            matches!(&snapshot.auth, AuthState::Connecting { detail } if *detail == wanted)
        })
        .await;
    }

    pub async fn until_error(&self) -> String {
        let snapshot = self
            .until(|snapshot| matches!(snapshot.auth, AuthState::Error { .. }))
            .await;
        let AuthState::Error { message } = snapshot.auth else {
            unreachable!()
        };
        message
    }

    /// The item ids in each loaded unit.
    pub fn contents(&self) -> Vec<(String, Vec<u64>)> {
        let units = self.gateway.units().into_iter();
        units
            .map(|unit| (unit.name, unit.items.iter().map(|item| item.id.0).collect()))
            .collect()
    }

    pub fn loose(&self) -> Vec<u64> {
        let items = self.gateway.inventory();
        items.iter().map(|item| item.id.0).collect()
    }

    pub async fn transfer(
        &self,
        from: &str,
        to: &str,
        items: &[u64],
    ) -> Result<(), UserFacingError> {
        let request = TransferRequest {
            account_id: RECORDED.steam_id.clone(),
            from: from.into(),
            to: to.into(),
            item_ids: ids(items),
        };
        self.gateway.transfer_items(request).await
    }

    pub async fn plan(&self, steps: &[(&str, &str, &[u64])]) -> Result<(), UserFacingError> {
        let steps = steps.iter().map(|(from, to, items)| PlanRequestStep {
            from: (*from).into(),
            to: (*to).into(),
            item_ids: ids(items),
        });
        let request = PlanRequest {
            steps: steps.collect(),
        };
        self.gateway.transfer_plan(request).await
    }

    pub fn cooldown(&self) -> Option<String> {
        let key = format!("steam-login-cooldown-until:{}", RECORDED.steam_id);
        self.store.cache.lock().unwrap().get(&key).cloned()
    }
}

pub fn gateway(
    steam: &Arc<FakeSteam>,
    store: &Arc<MemoryStore>,
    file: &SessionFile,
    clock: &NowMs,
    session: SavedSession,
) -> Arc<RealGateway> {
    Arc::new(RealGateway::new(RealGatewayOptions {
        connector: Arc::clone(steam) as _,
        store: Arc::clone(store) as _,
        session_file: file.clone(),
        session,
        name_of: Arc::new(|item| format!("item {}", item.id)),
        now: Arc::clone(clock),
    }))
}

fn ids(items: &[u64]) -> Vec<String> {
    items.iter().map(u64::to_string).collect()
}

pub fn is_ready(snapshot: &StorageSnapshot) -> bool {
    matches!(snapshot.auth, AuthState::Ready { .. })
}

#[track_caller]
pub fn refused<T: std::fmt::Debug>(result: Result<T, UserFacingError>) -> (u16, String) {
    let error = result.unwrap_err();
    (error.status, error.message)
}

/// Puts a folder where the saved login is, which nothing deletes as a file. The closure puts the
/// login back.
pub fn block_deletion(sessions: &Path, steam_id: &str) -> impl FnOnce() + use<> {
    let login = sessions.join(format!("{steam_id}.json"));
    let aside = sessions.join("aside");
    fs::rename(&login, &aside).unwrap();
    fs::create_dir(&login).unwrap();
    move || {
        fs::remove_dir(&login).unwrap();
        fs::rename(aside, login).unwrap();
    }
}

/// Long enough for everything already under way, too short for any retry.
pub async fn settle() {
    sleep(Duration::from_millis(50)).await;
}
