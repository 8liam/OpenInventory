use std::time::Duration;

use oi_core::storage::types::AuthState;
use oi_steam::gateway::StorageGateway;
use tokio::time::{Instant, sleep};

use crate::items::{loose, stored, unit};
use crate::world::{START_MS, World, is_ready, refused, settle};

const THROTTLED: &str = "Steam is rate-limiting logins from this network.";
const REPLACED: &str = "This Steam account is signed in somewhere else (another OpenInventory or the Steam app). Steam allows one client session at a time, so close the other one, then press Sign in to take over.";

#[tokio::test(start_paused = true)]
async fn waits_longer_after_every_lost_connection() {
    let world = World::new(vec![loose(1)]);
    world.gc.rules(|rules| rules.logons = [63; 10].into());
    world.gateway.ensure_connected();
    let waits = [
        (2, "2s"),
        (4, "4s"),
        (8, "8s"),
        (16, "16s"),
        (32, "32s"),
        (64, "64s"),
        (128, "2 min"),
        (256, "4 min"),
        (300, "5 min"),
        (300, "5 min"),
    ];
    for (seconds, wait) in waits {
        let lost = format!("Steam connection lost (AccountLogonDenied). Retrying in {wait}…");
        world.until_detail(&lost).await;
        world.gc.take_log();
        let refused_at = Instant::now();
        world.gc.until_asked("logon").await;
        let late = refused_at.elapsed().as_secs_f64() - f64::from(seconds);
        assert!((-0.1..0.1).contains(&late), "{wait}: {late}");
    }
    world.synced().await;
    // A logon that worked starts the waits over.
    world.gc.rules(|rules| rules.logons = [63].into());
    world.gc.hang_up();
    let lost = "Steam connection lost (AccountLogonDenied). Retrying in 2s…";
    world.until_detail(lost).await;
    assert_eq!(world.contents(), []);
    world.synced().await;
}

#[tokio::test(start_paused = true)]
async fn keeps_showing_units_while_it_reconnects() {
    let world = World::ready(vec![unit(10, "One"), stored(11, 10)]).await;
    world.gc.rules(|rules| rules.logons = [63].into());
    world.gc.hang_up();
    world
        .until_detail("Steam connection lost (AccountLogonDenied). Retrying in 2s…")
        .await;
    assert_eq!(world.contents(), [("One".into(), vec![11])]);
    world.gc.take_log();
    world.synced().await;
    // Nothing changed meanwhile, so nothing is read again.
    assert_eq!(world.gc.take_log(), ["logon", "play", "hello"]);
}

#[tokio::test(start_paused = true)]
async fn a_blip_is_none_of_the_users_business() {
    let world = World::ready(vec![loose(1)]).await;
    let ready = world.gateway.subscribe_ready();
    let before = world.gateway.snapshot();
    world.gc.hang_up();
    sleep(Duration::from_secs(30)).await;
    assert_eq!(world.gc.take_log()[0], "logon");
    assert_eq!(world.gateway.snapshot().auth, before.auth);
    assert_eq!(*ready.borrow(), 1);
    world.gateway.refresh_units(false).await.unwrap();
    assert_eq!(world.gc.take_log(), ["play", "hello"]);
}

#[tokio::test(start_paused = true)]
async fn a_session_taken_over_is_not_taken_back_by_itself() {
    let world = World::ready(vec![unit(10, "One")]).await;
    world.gc.log_off(34);
    assert_eq!(world.until_error().await, REPLACED);
    assert!(world.gateway.snapshot().units.is_empty());
    sleep(Duration::from_secs(3000)).await;
    world.gateway.ensure_connected();
    settle().await;
    assert_eq!(world.gc.count("logon"), 0);

    assert!(world.file.load().is_some(), "the login is still good");
    world.gateway.reconnect().await.unwrap();
    world.synced().await;
    assert_eq!(world.gc.count("logon"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_rejected_token_is_deleted() {
    for (eresult, name) in [(5, "InvalidPassword"), (27, "Expired")] {
        let world = World::new(vec![loose(1)]);
        world.gc.rules(|rules| rules.logons = [eresult].into());
        world.gateway.ensure_connected();
        let message = format!("Steam rejected the saved login ({name}). Sign in again.");
        assert_eq!(world.until_error().await, message);
        assert_eq!(world.file.load(), None);
        sleep(Duration::from_secs(3000)).await;
        assert_eq!(world.gc.count("logon"), 1);
        let again = world.gateway.reconnect().await;
        let message = "Sign in again with the QR code.";
        assert_eq!(refused(again), (409, message.into()));
    }
}

#[tokio::test(start_paused = true)]
async fn a_throttle_is_waited_out_even_across_a_restart() {
    let mut world = World::new(vec![loose(1)]);
    world.gc.rules(|rules| rules.logons = [84].into());
    world.gateway.ensure_connected();
    let detail = format!("{THROTTLED} Retrying in 15 min…");
    world.until_detail(&detail).await;
    let until: i64 = world.cooldown().unwrap().parse().unwrap();
    assert!((900_000..901_000).contains(&(until - START_MS)), "{until}");

    sleep(Duration::from_secs(600)).await;
    world.restart().await;
    world.gateway.ensure_connected();
    world
        .until_detail(&format!("{THROTTLED} Retrying in 5 min…"))
        .await;
    // Pressing the button does not get around it either.
    world.gateway.reconnect().await.unwrap();
    assert_eq!(
        world.detail(),
        Some(format!("{THROTTLED} Retrying in 5 min…"))
    );
    sleep(Duration::from_secs(298)).await;
    assert_eq!(world.gc.count("logon"), 1);
    world.synced().await;
    assert_eq!(world.gc.count("logon"), 2);
    assert_eq!(world.cooldown().unwrap(), "0");
}

#[tokio::test(start_paused = true)]
async fn an_unreadable_token_is_an_error_not_a_crash() {
    let world = World::new(vec![]);
    let mut broken = world.file.load().unwrap();
    broken.refresh_token = "nonsense".into();
    world.file.save(&broken).unwrap();
    world.gateway.reconnect().await.unwrap();
    let message = world.until_error().await;
    assert!(
        message.starts_with("Steam rejected the saved login ("),
        "{message}"
    );
    assert!(message.ends_with("). Sign in again."), "{message}");
    assert!(!message.contains("nonsense"));
    assert_eq!(world.file.load(), Some(broken));
}

#[tokio::test(start_paused = true)]
async fn disconnecting_keeps_the_login_and_the_stored_units() {
    let world = World::ready(vec![unit(10, "One"), stored(11, 10)]).await;
    world.gateway.disconnect().await;
    let snapshot = world.gateway.snapshot();
    assert_eq!(snapshot.auth, AuthState::SignedOut);
    assert!(snapshot.units.is_empty());
    assert!(world.gateway.units().is_empty() && world.loose().is_empty());
    assert!(world.file.load().is_some());
    assert_eq!(world.store.unit_ids(), ["10"]);
    settle().await;
    assert_eq!(world.gc.take_log(), ["logoff"]);
    world.gateway.ensure_connected();
    settle().await;
    assert_eq!(
        world.gc.take_log(),
        [""; 0],
        "only reconnect starts it again"
    );
    world.gateway.reconnect().await.unwrap();
    world.until(is_ready).await;
}

#[tokio::test(start_paused = true)]
async fn dropping_the_gateway_logs_off() {
    let World { gateway, gc, .. } = World::ready(vec![loose(1)]).await;
    drop(gateway);
    settle().await;
    assert_eq!(gc.take_log(), ["logoff"]);
}
