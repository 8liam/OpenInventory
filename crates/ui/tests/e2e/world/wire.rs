//! Steam that speaks its wire format: the fake Steam and Game Coordinator of the gateway's own
//! tests (`crates/steam/tests`), under the real gateway. One account, the recorded one.

use super::tap::PATIENCE;
use crate::coordinator::Coordinator;
use crate::fake_steam::FakeSteam;
use crate::goldens::RECORDED;
use crate::items::Item;
use oi_server::{GatewayParts, SteamSource};
use oi_steam::accounts::{CreateGateway, CreateSignIn, SavedSession, SessionStore, SteamSignIn};
use oi_steam::gateway::{RealGateway, RealGatewayOptions, StorageGateway};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::runtime::{Builder, Runtime};

/// What costs something, or cannot be undone: these are the requests a test counts.
const SPENDING: [&str; 5] = ["activate", "next offer", "add", "remove", "name"];
/// How often a wait looks at what the Coordinator wrote down. It has no way to tell.
const LOOK: Duration = Duration::from_millis(10);

pub struct Wire {
    /// What the account holds, until Steam starts with it.
    items: Mutex<Option<Vec<Item>>>,
    started: OnceLock<(Arc<FakeSteam>, Coordinator)>,
    /// Steam's own threads. It outlives the server, which a restart stops with its threads.
    threads: Mutex<Option<Runtime>>,
    /// Everything the Coordinator was asked so far.
    log: Mutex<Vec<String>>,
}

/// The saved login of the one account, as the app would have written it.
pub fn save_login(data_dir: &Path) {
    let session = SavedSession {
        refresh_token: RECORDED.refresh_token.clone(),
        account_name: "recorded".to_owned(),
        steam_id: RECORDED.steam_id.clone(),
        display_name: None,
    };
    let sessions = SessionStore::new(data_dir.to_owned());
    let file = sessions.for_account(&RECORDED.steam_id).unwrap();
    file.save(&session).unwrap();
}

impl Wire {
    pub fn new(items: Vec<Item>) -> Self {
        let mut threads = Builder::new_multi_thread();
        let threads = threads.worker_threads(1).enable_all().build().unwrap();
        Self {
            items: Mutex::new(Some(items)),
            started: OnceLock::new(),
            threads: Mutex::new(Some(threads)),
            log: Mutex::default(),
        }
    }

    /// Starts on the first call.
    fn steam(&self) -> &(Arc<FakeSteam>, Coordinator) {
        self.started.get_or_init(|| {
            let items = self.items.lock().unwrap().take().unwrap();
            let threads = self.threads.lock().unwrap();
            let _on_them = threads.as_ref().unwrap().enter();
            Coordinator::start(items)
        })
    }

    pub fn gc(&self) -> &Coordinator {
        &self.started.get().unwrap().1
    }

    pub fn log(&self) -> Vec<String> {
        let mut log = self.log.lock().unwrap();
        if let Some((_, gc)) = self.started.get() {
            log.extend(gc.take_log());
        }
        log.clone()
    }

    /// The requests that start with `start`, oldest first.
    pub fn asked(&self, start: &str) -> Vec<String> {
        let log = self.log().into_iter();
        log.filter(|entry| entry.starts_with(start)).collect()
    }

    /// Everything asked for that spends something.
    pub fn spent(&self) -> Vec<String> {
        let log = self.log().into_iter();
        log.filter(|entry| SPENDING.iter().any(|start| entry.starts_with(start)))
            .collect()
    }

    /// Waits until the Coordinator has been asked `times` for something that starts with `start`.
    #[track_caller]
    pub fn until_asked_times(&self, start: &str, times: usize) {
        let deadline = Instant::now() + PATIENCE;
        while self.asked(start).len() < times {
            let log = self.log();
            assert!(
                Instant::now() < deadline,
                "{start} did not come {times} times: {log:?}"
            );
            std::thread::sleep(LOOK);
        }
    }

    #[track_caller]
    pub fn until_asked(&self, start: &str) {
        self.until_asked_times(start, 1);
    }
}

impl Drop for Wire {
    /// The last owner may be one of the server's threads, which must not wait for others.
    fn drop(&mut self) {
        if let Some(threads) = self.threads.lock().unwrap().take() {
            threads.shutdown_background();
        }
    }
}

pub struct WireSteam(pub Arc<Wire>);

impl SteamSource for WireSteam {
    fn create_gateway(&self, parts: GatewayParts) -> CreateGateway {
        let connector = Arc::clone(&self.0.steam().0);
        Box::new(move |session: SavedSession| {
            let gateway: Arc<dyn StorageGateway> = Arc::new(RealGateway::new(RealGatewayOptions {
                connector: Arc::clone(&connector) as _,
                store: Arc::clone(&parts.store),
                session_file: parts.sessions.for_account(&session.steam_id)?,
                session,
                name_of: Arc::clone(&parts.name_of),
                now: Arc::clone(&parts.now),
            }));
            Ok(gateway)
        })
    }

    fn create_sign_in(&self) -> CreateSignIn {
        let connector = Arc::clone(&self.0.steam().0);
        Box::new(move |on_signed_in| Arc::new(SteamSignIn::new(connector, on_signed_in)))
    }
}
