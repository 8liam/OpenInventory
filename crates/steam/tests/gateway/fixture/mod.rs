//! The gateway of the parity harness, on a small world of its own.

use std::path::Path;
use std::sync::Arc;

use oi_core::organiser::types::{PlanRequest, PlanRequestStep};
use oi_core::storage::types::{AuthState, PlanProgress, TransferRequest, TransferState};
use oi_steam::accounts::{AccountManager, AccountManagerOptions, SavedSession, SessionStore};
use oi_steam::gateway::StorageGateway;
use oi_steam::gateway::fixture::{FixtureError, FixtureSteam};
use tempfile::TempDir;

use crate::memory_store::MemoryStore;
use crate::world::{START_MS, refused};

const ONE: &str = "76561198000000001";
const TWO: &str = "76561198000000002";

fn load(scenario: &str) -> Result<FixtureSteam, FixtureError> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gateway/fixture");
    FixtureSteam::load(&directory, scenario)
}

struct Fixture {
    gateway: Arc<dyn StorageGateway>,
    sessions: SessionStore,
    _dir: TempDir,
}

fn fixture(scenario: &str, steam_id: &str) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let sessions = SessionStore::new(dir.path());
    let file = sessions.for_account(steam_id).unwrap();
    let steam = load(scenario).unwrap();
    Fixture {
        gateway: steam
            .gateway(steam_id, file, Arc::new(|| START_MS))
            .unwrap(),
        sessions,
        _dir: dir,
    }
}

fn request(from: &str, to: &str, items: &[&str]) -> TransferRequest {
    TransferRequest {
        account_id: ONE.into(),
        from: from.into(),
        to: to.into(),
        item_ids: items.iter().map(|id| (*id).to_owned()).collect(),
    }
}

fn step(from: &str, to: &str, items: &[&str]) -> PlanRequestStep {
    let TransferRequest {
        from, to, item_ids, ..
    } = request(from, to, items);
    PlanRequestStep { from, to, item_ids }
}

fn ids(items: &[Arc<oi_steam::GcItem>]) -> Vec<u64> {
    items.iter().map(|item| item.id.0).collect()
}

#[test]
fn says_which_file_or_scenario_is_missing() {
    let missing = load("nope").err().unwrap();
    assert_eq!(missing.to_string(), "there is no scenario nope");
    let missing = FixtureSteam::load(Path::new("/nowhere"), "main")
        .err()
        .unwrap();
    assert_eq!(
        missing.to_string(),
        "could not read /nowhere/scenarios.json"
    );
}

#[tokio::test]
async fn starts_connected_at_revision_one_and_every_change_adds_one() {
    let Fixture { gateway, .. } = fixture("main", ONE);
    let snapshot = gateway.snapshot();
    let display_name = Some("One".into());
    assert_eq!(snapshot.auth, AuthState::Ready { display_name });
    assert_eq!(snapshot.revision, 1);
    let units: Vec<_> = snapshot
        .units
        .iter()
        .map(|unit| (unit.name.as_str(), unit.item_count, unit.loaded))
        .collect();
    assert_eq!(units, [("Skins", 1, true), ("Nearly full", 999, true)]);
    assert_eq!(ids(&gateway.inventory()), [1, 2, 70, 71]);
    assert_eq!(ids(&gateway.units()[0].items), [11]);

    gateway.ensure_connected();
    assert_eq!(gateway.snapshot().revision, 1);
    gateway.notify_changed();
    gateway.refresh_units(true).await.unwrap();
    gateway.rename_unit("10", "Knives").await.unwrap();
    assert_eq!(gateway.snapshot().revision, 4);
    assert_eq!(*gateway.subscribe().borrow(), 4);
    assert_eq!(gateway.snapshot().units[0].name, "Knives");
    assert_eq!(gateway.units()[0].name, "Knives");
    let unknown = gateway.rename_unit("11", "x").await;
    assert_eq!(refused(unknown), (404, "Storage unit not found".into()));
    let cookies = gateway.web_cookies(false).await;
    assert_eq!(
        refused(cookies),
        (500, "Steam Community is not in the fixture".into())
    );
    assert_eq!(gateway.snapshot().revision, 4, "a refusal is no change");
}

#[tokio::test]
async fn a_transfer_is_checked_then_stays_running_until_cancelled() {
    let Fixture { gateway, .. } = fixture("main", ONE);
    gateway.cancel_transfer();
    gateway.dismiss_transfer();
    let missing = "Some of those items are no longer in the source. Refresh and try again.";
    for (from, to, items, expected) in [
        (
            "inventory",
            "10",
            &[][..],
            (400, "Select between 1 and 1000 items"),
        ),
        (
            "10",
            "10",
            &["11"],
            (400, "Source and destination are the same"),
        ),
        ("inventory", "99", &["1"], (404, "Storage unit not found")),
        ("inventory", "10", &["11"], (409, missing)),
        (
            "inventory",
            "20",
            &["1", "2"],
            (400, "Nearly full can hold 1 more items"),
        ),
    ] {
        let transfer = gateway.transfer_items(request(from, to, items)).await;
        let (status, message) = refused(transfer);
        assert_eq!((status, message.as_str()), expected);
    }
    assert_eq!(gateway.snapshot().revision, 1);

    let plan = PlanRequest {
        steps: vec![
            step("10", "inventory", &["11"]),
            step("inventory", "20", &["1", "2", "2"]),
        ],
    };
    gateway.transfer_plan(plan).await.unwrap();
    let running = TransferState::Running {
        total: 3,
        done: 0,
        from_name: "Skins".into(),
        to_name: "Inventory".into(),
        plan: Some(PlanProgress { step: 1, steps: 2 }),
    };
    assert_eq!(gateway.snapshot().transfer, running);
    let second = gateway
        .transfer_items(request("inventory", "10", &["1"]))
        .await;
    assert_eq!(
        refused(second),
        (409, "A transfer is already running".into())
    );
    gateway.dismiss_transfer();
    assert_eq!(gateway.snapshot().transfer, running);

    gateway.cancel_transfer();
    let TransferState::Finished {
        cancelled: true,
        done: 0,
        failures,
        ..
    } = gateway.snapshot().transfer
    else {
        panic!()
    };
    assert!(failures.is_empty());
    gateway.dismiss_transfer();
    assert_eq!(gateway.snapshot().transfer, TransferState::Idle);
    assert_eq!(gateway.snapshot().revision, 4);
}

#[tokio::test]
async fn terminals_run_for_a_week_and_go_through_their_offers() {
    let Fixture { gateway, .. } = fixture("main", ONE);
    gateway.activate_terminal("70").await.unwrap();
    let terminal = gateway.inventory()[2].clone();
    let week = 7 * 24 * 60 * 60;
    let expiry = u32::try_from(START_MS / 1000 + week).unwrap();
    assert_eq!(terminal.attribute_u32(183), Some(expiry));
    assert_eq!(terminal.attribute_u32(169), Some(3));

    assert_eq!(ids(&gateway.terminal_offer("70").await.unwrap()), [91]);
    let changed = gateway.request_next_offer("70", Some("92")).await;
    let message =
        "This Terminal has a different offer now, so nothing was given up. Look at that one first.";
    assert_eq!(refused(changed), (409, message.into()));
    let next = gateway.request_next_offer("70", Some("91")).await;
    assert_eq!(ids(&next.unwrap()), [92]);
    assert_eq!(ids(&gateway.terminal_offer("70").await.unwrap()), [92]);
    let terminal = gateway.inventory()[2].clone();
    assert_eq!(terminal.attribute_u32(169), Some(4_294_967_291));
    let order: Vec<_> = terminal
        .attribute
        .iter()
        .map(|attribute| attribute.def_index)
        .collect();
    assert_eq!(order, [Some(80), Some(183), Some(169)]);

    let last = gateway.request_next_offer("70", None).await;
    assert_eq!(refused(last), (409, "This is the final offer".into()));
    let none = gateway.request_next_offer("71", None).await;
    assert_eq!(
        refused(none),
        (409, "This Terminal has no offer yet".into())
    );
    assert!(gateway.terminal_offer("71").await.unwrap().is_empty());
    assert_eq!(gateway.snapshot().revision, 3);
}

#[tokio::test]
async fn a_scenario_changes_how_an_account_starts() {
    let Fixture { gateway, .. } = fixture("troubled", ONE);
    let snapshot = gateway.snapshot();
    assert!(snapshot.loading_units);
    assert_eq!(snapshot.sync_error.as_deref(), Some("CS2 is busy"));
    assert!(matches!(
        snapshot.transfer,
        TransferState::Running {
            total: 12,
            done: 5,
            ..
        }
    ));
    let loaded: Vec<_> = snapshot.units.iter().map(|unit| unit.loaded).collect();
    assert_eq!(loaded, [false, true]);
    assert_eq!(gateway.units().len(), 1);
    gateway.cancel_transfer();
    let transfer = gateway
        .transfer_items(request("10", "inventory", &["11"]))
        .await;
    let message = "That storage unit hasn't finished loading yet";
    assert_eq!(refused(transfer), (409, message.into()));
    let reconnected = gateway.reconnect().await;
    let message = "Sign in again with the QR code.";
    assert_eq!(refused(reconnected), (409, message.into()));

    let Fixture { gateway, .. } = fixture("troubled", TWO);
    let ready = gateway.subscribe_ready();
    assert_eq!(gateway.snapshot().auth, AuthState::Idle);
    assert!(gateway.inventory().is_empty());
    gateway.ensure_connected();
    gateway.ensure_connected();
    assert_eq!((gateway.snapshot().revision, *ready.borrow()), (2, 1));
    assert_eq!(ids(&gateway.inventory()), [5]);

    let Fixture { gateway, .. } = fixture("offline", ONE);
    let snapshot = gateway.snapshot();
    let detail = "Waiting".into();
    assert_eq!(snapshot.auth, AuthState::Connecting { detail });
    assert!(snapshot.units.is_empty() && !snapshot.loading_units);
    assert_eq!(snapshot.sync_error, None);
    assert!(gateway.inventory().is_empty() && gateway.units().is_empty());
    let Fixture { gateway, .. } = fixture("offline", TWO);
    assert!(matches!(gateway.snapshot().auth, AuthState::Ready { .. }));
    assert!(gateway.inventory().is_empty());
}

#[tokio::test]
async fn signing_out_hides_everything_and_deletes_the_login() {
    let world = fixture("main", ONE);
    let file = world.sessions.for_account(ONE).unwrap();
    let session: SavedSession = serde_json::from_str(&format!(
        r#"{{"refreshToken":"t","accountName":"one","steamId":"{ONE}"}}"#
    ))
    .unwrap();
    file.save(&session).unwrap();
    world.gateway.disconnect().await;
    let snapshot = world.gateway.snapshot();
    assert_eq!(
        (snapshot.auth, snapshot.revision),
        (AuthState::SignedOut, 2)
    );
    assert!(snapshot.units.is_empty() && world.gateway.inventory().is_empty());
    assert!(file.load().is_some());
    world.gateway.reconnect().await.unwrap();
    assert_eq!(world.gateway.snapshot().units.len(), 2);
    world.gateway.logout().await.unwrap();
    assert_eq!(file.load(), None);
    assert_eq!(world.gateway.snapshot().revision, 4);
}

#[tokio::test]
async fn a_sign_in_adds_the_scenarios_account_with_three_changes() {
    let dir = tempfile::tempdir().unwrap();
    let sessions = SessionStore::new(dir.path());
    let app = |scenario, saved: &[&str]| {
        let steam = load(scenario).unwrap();
        let login = |steam_id: &&str| SavedSession {
            refresh_token: "t".into(),
            account_name: "a".into(),
            steam_id: (*steam_id).into(),
            display_name: None,
        };
        AccountManager::new(AccountManagerOptions {
            store: Arc::new(MemoryStore::default()),
            sessions: sessions.clone(),
            create_gateway: steam.create_gateway(sessions.clone(), Arc::new(|| START_MS)),
            create_sign_in: steam.create_sign_in(),
            saved: saved.iter().map(login).collect(),
        })
    };
    let manager = app("main", &[ONE]).unwrap();
    assert_eq!(manager.snapshot().revision, 0);
    manager.start_login().await;
    let snapshot = manager.snapshot();
    assert_eq!(snapshot.login, AuthState::SignedOut);
    assert_eq!(snapshot.revision, 3);
    assert_eq!(snapshot.last_login.unwrap().steam_id, TWO);
    assert_eq!(snapshot.accounts[1].display_name.as_deref(), Some("Two"));
    assert_eq!(snapshot.accounts[1].snapshot.revision, 1);
    assert!(sessions.for_account(TWO).unwrap().load().is_some());

    let manager = app("troubled", &[]).unwrap();
    let message = "No luck".into();
    assert_eq!(manager.snapshot().login, AuthState::Error { message });
    manager.start_login().await;
    assert_eq!(manager.snapshot().login, AuthState::SignedOut);
    let unknown = app("main", &["76561198000000007"]).err().unwrap();
    assert_eq!(unknown.to_string(), "No fixture account 76561198000000007");
}
