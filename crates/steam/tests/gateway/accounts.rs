use std::sync::{Arc, Mutex};
use std::time::Duration;

use oi_core::accounts::types::AccountLabel;
use oi_core::storage::types::{AuthState, LoginResult};
use oi_steam::accounts::{
    AccountManager, AccountManagerOptions, AccountStore, OnSignedIn, SavedSession, SessionStore,
    SignIn, bootstrap_accounts,
};
use oi_steam::net::BoxFuture;
use tempfile::TempDir;
use tokio::sync::watch;
use tokio::time::{sleep, timeout};

use crate::coordinator::Coordinator;
use crate::items::{loose, stored, unit};
use crate::memory_store::MemoryStore;
use crate::world::{block_deletion, clock, gateway, is_ready, refused, session, settle};

const ONE: &str = "76561190000000001";
const TWO: &str = "76561190000000002";
const COOLDOWN: &str = "1234567890123";

/// A sign-in that whoever holds it can approve.
struct Dialog {
    changes: watch::Sender<u64>,
    starts: Mutex<u32>,
}

impl SignIn for Dialog {
    fn state(&self) -> AuthState {
        AuthState::SignedOut
    }

    fn subscribe(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }

    fn start(&self) -> BoxFuture<'_, ()> {
        *self.starts.lock().unwrap() += 1;
        Box::pin(std::future::ready(()))
    }

    fn cancel(&self) {
        self.changes.send_modify(|count| *count += 1);
    }
}

fn login(steam_id: &str) -> SavedSession {
    SavedSession {
        steam_id: steam_id.into(),
        ..session()
    }
}

struct App {
    manager: AccountManager,
    approve: OnSignedIn,
    dialog: Arc<Dialog>,
    gc: Coordinator,
    store: Arc<MemoryStore>,
    sessions: SessionStore,
    dir: TempDir,
}

fn app(saved: &[&str]) -> App {
    let dir = tempfile::tempdir().unwrap();
    let sessions = SessionStore::new(dir.path());
    for steam_id in saved {
        let file = sessions.for_account(steam_id).unwrap();
        let session = SavedSession {
            display_name: Some("Saved".into()),
            ..login(steam_id)
        };
        file.save(&session).unwrap();
    }
    let (steam, gc) = Coordinator::start(vec![loose(1), unit(10, "One"), stored(11, 10)]);
    let store = Arc::new(MemoryStore::default());
    // Tracked, but its login was deleted when Steam rejected it.
    store.add_account("76561190000000009").unwrap();
    let dialog = Arc::new(Dialog {
        changes: watch::Sender::new(0),
        starts: Mutex::default(),
    });
    let approve: Arc<Mutex<Option<OnSignedIn>>> = Arc::default();
    let manager = AccountManager::new(AccountManagerOptions {
        store: Arc::clone(&store) as _,
        sessions: sessions.clone(),
        create_gateway: Box::new({
            let (store, sessions, clock) = (Arc::clone(&store), sessions.clone(), clock());
            move |session| {
                let file = sessions.for_account(&session.steam_id)?;
                Ok(gateway(&steam, &store, &file, &clock, session))
            }
        }),
        create_sign_in: Box::new({
            let (dialog, approve) = (Arc::clone(&dialog), Arc::clone(&approve));
            move |on_signed_in| {
                *approve.lock().unwrap() = Some(on_signed_in);
                dialog
            }
        }),
        saved: bootstrap_accounts(&*store, &sessions).unwrap(),
    })
    .unwrap();
    let approve = approve.lock().unwrap().take().unwrap();
    App {
        manager,
        approve,
        dialog,
        gc,
        store,
        sessions,
        dir,
    }
}

impl App {
    async fn until_ready(&self, count: usize) {
        let mut changes = self.manager.subscribe();
        let waiting = async {
            loop {
                let accounts = self.manager.snapshot().accounts;
                let ready = accounts
                    .iter()
                    .filter(|account| is_ready(&account.snapshot));
                if ready.count() == count {
                    return;
                }
                changes.changed().await.unwrap();
            }
        };
        timeout(Duration::from_secs(600), waiting).await.unwrap();
    }

    fn names(&self) -> Vec<Option<String>> {
        let accounts = self.manager.snapshot().accounts.into_iter();
        accounts.map(|account| account.display_name).collect()
    }
}

#[tokio::test(start_paused = true)]
async fn accounts_connect_on_first_use_and_only_those_asked_for() {
    let app = app(&[ONE, TWO]);
    assert_eq!(app.manager.ids(), [ONE, TWO]);
    let snapshot = app.manager.snapshot();
    assert_eq!(snapshot.accounts.len(), 2);
    assert_eq!(snapshot.accounts[0].snapshot.auth, AuthState::Idle);
    assert_eq!(snapshot.login, AuthState::SignedOut);
    assert_eq!(snapshot.last_login, None);
    sleep(Duration::from_secs(5)).await;
    assert_eq!(app.gc.take_log(), [""; 0]);

    let mut ready = app.manager.subscribe_ready();
    assert_eq!(app.manager.get(TWO).unwrap().steam_id(), TWO);
    app.until_ready(1).await;
    assert_eq!(app.gc.count("logon"), 1);
    let account = ready.recv().await.unwrap();
    assert_eq!(
        (account.steam_id.as_str(), account.gateway.steam_id()),
        (TWO, TWO)
    );
    assert!(ready.try_recv().is_err());

    assert_eq!(app.manager.all().len(), 2);
    app.until_ready(2).await;
    let unknown = (404, "Unknown account".to_owned());
    for steam_id in ["76561190000000009", "x"] {
        assert_eq!(refused(app.manager.get(steam_id).map(drop)), unknown);
        assert_eq!(refused(app.manager.notify_changed(steam_id)), unknown);
        assert_eq!(refused(app.manager.remove(steam_id).await), unknown);
        assert_eq!(refused(app.manager.set_label("x", None).await), unknown);
    }
}

#[tokio::test(start_paused = true)]
async fn every_change_of_an_account_or_the_dialog_moves_the_revision_on() {
    let app = app(&[ONE]);
    let mut changes = app.manager.subscribe();
    let before = app.manager.snapshot().revision;
    app.manager.notify_changed(ONE).unwrap();
    app.manager.notify_changed(ONE).unwrap();
    app.manager.cancel_login();
    let snapshot = app.manager.snapshot();
    assert_eq!(snapshot.revision, before + 3);
    assert_eq!(snapshot.accounts[0].snapshot.revision, 2);
    settle().await;
    assert_eq!(*changes.borrow_and_update(), before + 3);

    let label = Some(AccountLabel::Trade);
    app.manager.set_label(ONE, label).await.unwrap();
    assert!(changes.has_changed().unwrap());
    let snapshot = app.manager.snapshot();
    assert_eq!(snapshot.revision, before + 4);
    assert_eq!(snapshot.accounts[0].account.label, label);
    app.manager.start_login().await;
    assert_eq!(*app.dialog.starts.lock().unwrap(), 1);
}

#[tokio::test(start_paused = true)]
async fn signing_in_adds_the_account_and_connects_it() {
    let app = app(&[ONE]);
    (app.approve)(login(TWO)).await.unwrap();
    let snapshot = app.manager.snapshot();
    let added = LoginResult {
        sequence: 1,
        steam_id: TWO.into(),
        added: true,
    };
    assert_eq!(snapshot.last_login, Some(added));
    assert_eq!(app.manager.ids(), [ONE, TWO]);
    let saved = app.sessions.for_account(TWO).unwrap().load();
    assert_eq!(saved, Some(login(TWO)));
    app.until_ready(1).await;
    assert_eq!(app.gc.count("logon"), 1);
}

#[tokio::test(start_paused = true)]
async fn signing_in_again_replaces_the_connection_and_keeps_the_rest() {
    let app = app(&[ONE]);
    let label = Some(AccountLabel::Main);
    app.manager.set_label(ONE, label).await.unwrap();
    assert_eq!(app.names(), [Some("Saved".into())]);
    let old = app.manager.get(ONE).unwrap();
    app.until_ready(1).await;
    app.gc.persona_name("Liam");
    settle().await;
    assert_eq!(app.names(), [Some("Liam".into())]);

    let fresh = SavedSession {
        account_name: "renamed".into(),
        ..login(ONE)
    };
    (app.approve)(fresh.clone()).await.unwrap();
    assert_eq!(old.snapshot().auth, AuthState::SignedOut);
    assert_eq!(app.names(), [Some("Saved".into())], "until Steam says");
    let snapshot = app.manager.snapshot();
    let again = LoginResult {
        sequence: 1,
        steam_id: ONE.into(),
        added: false,
    };
    assert_eq!(snapshot.last_login, Some(again));
    assert_eq!(snapshot.accounts[0].account.label, label);
    app.until_ready(1).await;
    settle().await;
    let log = app.gc.take_log();
    let logons = log.iter().filter(|entry| entry.contains("log"));
    let mut logons: Vec<_> = logons.map(String::as_str).collect();
    logons.sort_unstable();
    assert_eq!(logons, ["logoff", "logon", "logon"]);
    let saved = app.sessions.for_account(ONE).unwrap().load().unwrap();
    assert_eq!(saved, fresh);

    (app.approve)(login(ONE)).await.unwrap();
    assert_eq!(app.manager.snapshot().last_login.unwrap().sequence, 2);
}

#[tokio::test(start_paused = true)]
async fn an_account_whose_login_was_rejected_comes_back_with_a_sign_in() {
    let app = app(&[]);
    assert_eq!(app.manager.ids(), [""; 0]);
    (app.approve)(login("76561190000000009")).await.unwrap();
    assert_eq!(app.manager.ids(), ["76561190000000009"]);
    assert!(app.manager.snapshot().last_login.unwrap().added);
}

#[tokio::test(start_paused = true)]
async fn removing_an_account_deletes_its_login_and_units_and_nobody_elses() {
    let app = app(&[ONE, TWO]);
    assert_eq!(app.manager.all().len(), 2);
    app.until_ready(2).await;
    sleep(Duration::from_secs(3)).await;
    assert_eq!(app.store.unit_ids(), ["10", "10"]);
    app.manager.remove(ONE).await.unwrap();
    assert_eq!(app.manager.ids(), [TWO]);
    assert_eq!(app.manager.snapshot().accounts.len(), 1);
    assert_eq!(app.store.unit_ids(), ["10"]);
    assert_eq!(app.sessions.for_account(ONE).unwrap().load(), None);
    assert!(app.sessions.for_account(TWO).unwrap().load().is_some());
    let tracked = app.store.list_accounts().unwrap();
    let tracked: Vec<_> = tracked.iter().map(|account| &account.steam_id).collect();
    assert_eq!(tracked, ["76561190000000009", TWO]);
}

#[tokio::test(start_paused = true)]
async fn an_account_whose_login_cannot_be_deleted_is_still_there_to_be_removed() {
    let app = app(&[ONE, TWO]);
    assert_eq!(app.manager.all().len(), 2);
    app.until_ready(2).await;
    let put_back = block_deletion(&app.dir.path().join("sessions"), ONE);
    let (status, message) = refused(app.manager.remove(ONE).await);
    assert_eq!(status, 500);
    assert!(message.contains("could not be removed"), "{message}");
    assert_eq!(app.manager.ids(), [ONE, TWO]);
    app.until_ready(2).await;

    put_back();
    app.manager.remove(ONE).await.unwrap();
    assert_eq!(app.manager.ids(), [TWO]);
    assert_eq!(app.sessions.for_account(ONE).unwrap().load(), None);
}

/// A data directory as the single-account version left it.
fn legacy() -> (TempDir, MemoryStore) {
    let dir = tempfile::tempdir().unwrap();
    let session = format!(r#"{{"refreshToken":"t","accountName":"a","steamId":"{ONE}"}}"#);
    std::fs::write(dir.path().join("session.json"), session).unwrap();
    let store = MemoryStore::default();
    store
        .set_cached("steam-login-cooldown-until", COOLDOWN)
        .unwrap();
    (dir, store)
}

#[test]
fn upgrading_moves_the_login_and_its_cooldown_to_the_account() {
    let (dir, store) = legacy();
    let saved = bootstrap_accounts(&store, &SessionStore::new(dir.path())).unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(
        (saved[0].steam_id.as_str(), saved[0].refresh_token.as_str()),
        (ONE, "t")
    );
    let accounts = store.list_accounts().unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(
        (accounts[0].steam_id.as_str(), accounts[0].label),
        (ONE, None)
    );
    let key = format!("steam-login-cooldown-until:{ONE}");
    assert_eq!(store.cached_stale(&key).unwrap().as_deref(), Some(COOLDOWN));
    assert!(!dir.path().join("session.json").exists());
}

#[test]
fn running_the_upgrade_twice_changes_nothing() {
    let (dir, store) = legacy();
    let sessions = SessionStore::new(dir.path());
    bootstrap_accounts(&store, &sessions).unwrap();
    let label = Some(AccountLabel::Main);
    store.set_account_label(ONE, label).unwrap();
    // A cooldown that has ended since must not come back.
    let key = format!("steam-login-cooldown-until:{ONE}");
    store.set_cached(&key, "0").unwrap();
    bootstrap_accounts(&store, &sessions).unwrap();
    let accounts = store.list_accounts().unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].label, label);
    assert_eq!(store.cached_stale(&key).unwrap().as_deref(), Some("0"));
}
