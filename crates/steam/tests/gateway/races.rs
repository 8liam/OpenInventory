//! Things happening at the same time.

use std::time::Duration;

use oi_core::storage::types::{AuthState, TransferState};
use oi_steam::gateway::StorageGateway;
use tokio::time::sleep;

use crate::goldens::RECORDED;
use crate::items::{loose, stored, terminal, unit};
use crate::world::{World, block_deletion, is_ready, refused, settle};

fn assert_signed_out(world: &World) {
    let snapshot = world.gateway.snapshot();
    assert_eq!(snapshot.auth, AuthState::SignedOut);
    assert!(snapshot.units.is_empty());
    assert!(!snapshot.loading_units);
    assert_eq!(snapshot.transfer, TransferState::Idle);
    assert_eq!(snapshot.sync_error, None);
}

#[tokio::test(start_paused = true)]
async fn logging_out_during_a_sync_leaves_nothing_behind() {
    let world = World::new(vec![unit(10, "One"), stored(11, 10), unit(20, "Two")]);
    world.gc.rules(|rules| rules.loads = false);
    world.gateway.ensure_connected();
    world.until(|snapshot| snapshot.loading_units).await;
    settle().await;
    world.gateway.logout().await.unwrap();
    assert_signed_out(&world);
    let revision = world.gateway.snapshot().revision;
    // The GC's late answer finds nobody.
    sleep(Duration::from_secs(600)).await;
    assert_signed_out(&world);
    assert_eq!(world.gateway.snapshot().revision, revision);
    assert_eq!(world.file.load(), None);
    assert!(world.store.unit_ids().is_empty());
    assert_eq!(world.gc.count("logon"), 1);

    let again = world.gateway.reconnect().await;
    let message = "Sign in again with the QR code.";
    assert_eq!(refused(again), (409, message.into()));
}

#[tokio::test(start_paused = true)]
async fn a_logged_out_gateway_leaves_the_next_login_alone() {
    let world = World::ready(vec![]).await;
    world.gateway.logout().await.unwrap();
    world.file.save(&crate::world::session()).unwrap();
    refused(world.gateway.reconnect().await);
    world.gateway.ensure_connected();
    settle().await;
    assert_eq!(world.gc.count("logon"), 0);
    assert!(world.file.load().is_some());
}

#[tokio::test(start_paused = true)]
async fn a_login_that_cannot_be_deleted_stays_signed_in_and_can_be_tried_again() {
    let world = World::ready(vec![unit(10, "One"), stored(11, 10)]).await;
    let sessions = world.dir.path().join("sessions");
    let put_back = block_deletion(&sessions, &RECORDED.steam_id);
    let message = "The saved sign-in could not be removed from this computer, so this account is \
        still signed in. Try signing out again.";
    assert_eq!(refused(world.gateway.logout().await), (500, message.into()));
    settle().await;
    assert!(is_ready(&world.gateway.snapshot()));
    assert_eq!(world.contents(), [("One".into(), vec![11])]);
    assert_eq!(world.store.unit_ids(), ["10"]);
    assert_eq!(world.gc.take_log(), [""; 0], "it did not log off");

    put_back();
    world.gateway.refresh_units(false).await.unwrap();
    world.gateway.logout().await.unwrap();
    assert_signed_out(&world);
    assert_eq!(world.file.load(), None);
}

#[tokio::test(start_paused = true)]
async fn logging_out_while_waiting_to_reconnect_stops_that() {
    let world = World::new(vec![]);
    world.gc.rules(|rules| rules.logons = [63].into());
    world.gateway.ensure_connected();
    world
        .until_detail("Steam connection lost (AccountLogonDenied). Retrying in 2s…")
        .await;
    world.gateway.logout().await.unwrap();
    sleep(Duration::from_secs(600)).await;
    assert_eq!(world.gc.count("logon"), 1);
    assert_signed_out(&world);
}

#[tokio::test(start_paused = true)]
async fn disconnecting_during_a_transfer_sends_nothing_more() {
    let world = World::ready(vec![loose(1), loose(2), loose(3), unit(10, "One")]).await;
    world.transfer("inventory", "10", &[1, 2, 3]).await.unwrap();
    world
        .until(|snapshot| matches!(snapshot.transfer, TransferState::Running { done: 1, .. }))
        .await;
    world.gateway.disconnect().await;
    assert_signed_out(&world);
    let revision = world.gateway.snapshot().revision;
    sleep(Duration::from_secs(600)).await;
    assert_eq!(world.gc.count("add"), 1);
    assert_signed_out(&world);
    assert_eq!(world.gateway.snapshot().revision, revision);
}

#[tokio::test(start_paused = true)]
async fn losing_steam_during_a_transfer_ends_it_with_the_item_in_doubt() {
    let world = World::ready(vec![loose(1), loose(2), unit(10, "One")]).await;
    world
        .gc
        .rules(|rules| rules.moves = [crate::coordinator::Move::Unconfirmed].into());
    world.transfer("inventory", "10", &[1, 2]).await.unwrap();
    settle().await;
    world.gc.hang_up();
    let TransferState::Finished {
        done: 0, failures, ..
    } = world.finished().await
    else {
        panic!()
    };
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].item_id, "1");
    assert_eq!(
        failures[0].reason,
        "The Game Coordinator did not confirm the move in time"
    );
    sleep(Duration::from_secs(600)).await;
    assert_eq!(world.gc.count("add"), 1);
}

#[tokio::test(start_paused = true)]
async fn only_one_transfer_runs_at_a_time() {
    let world = World::ready(vec![loose(1), loose(2), unit(10, "One")]).await;
    let first = world.transfer("inventory", "10", &[1]);
    let second = world.transfer("inventory", "10", &[2]);
    let (first, second) = tokio::join!(first, second);
    first.unwrap();
    let running = "A transfer is already running";
    assert_eq!(refused(second), (409, running.into()));
    let plan = world.plan(&[("inventory", "10", &[2])]).await;
    assert_eq!(refused(plan), (409, running.into()));
    world.finished().await;
    assert_eq!(world.gc.count("add"), 1);
}

#[tokio::test(start_paused = true)]
async fn two_clients_asking_for_the_next_offer_get_one_between_them() {
    let world = World::ready(vec![terminal(70)]).await;
    let gateway = &world.gateway;
    let (one, two) = tokio::join!(
        gateway.activate_terminal("70"),
        gateway.activate_terminal("70")
    );
    one.unwrap();
    two.unwrap();
    gateway.terminal_offer("70").await.unwrap();
    let (one, two) = tokio::join!(
        gateway.request_next_offer("70", None),
        gateway.request_next_offer("70", None)
    );
    assert_eq!(one.unwrap(), two.unwrap());
    assert_eq!(
        world.gc.take_log(),
        ["activate 70", "next offer 70 at 0", "next offer 70 at 3"]
    );
}

#[tokio::test(start_paused = true)]
async fn refreshes_that_have_not_started_are_one_refresh() {
    let world = World::ready(vec![
        unit(10, "One"),
        stored(11, 10),
        unit(20, "Two"),
        stored(21, 20),
    ])
    .await;
    world.gc.rules(|rules| rules.loads = false);
    let gateway = &world.gateway;
    let first = gateway.refresh_units(true);
    settle().await;
    assert_eq!(world.gc.take_log(), ["load 10"]);
    // The first may have read what the others want to see again, so it can't answer them.
    let (first, second, third) = tokio::join!(
        first,
        gateway.refresh_units(true),
        gateway.refresh_units(false)
    );
    first.unwrap();
    second.unwrap();
    third.unwrap();
    assert_eq!(world.gc.count("load 10"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_client_going_away_does_not_stop_its_request() {
    let world = World::ready(vec![unit(10, "One")]).await;
    drop(world.gateway.rename_unit("10", "Kept"));
    world
        .until(|snapshot| snapshot.units[0].name == "Kept")
        .await;
}

#[tokio::test(start_paused = true)]
async fn asking_to_reconnect_twice_logs_on_once() {
    let world = World::new(vec![]);
    world.gateway.ensure_connected();
    let (one, two) = tokio::join!(world.gateway.reconnect(), world.gateway.reconnect());
    one.unwrap();
    two.unwrap();
    world.synced().await;
    assert_eq!(world.gc.count("logon"), 1);
}
