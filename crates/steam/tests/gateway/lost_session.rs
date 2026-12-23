//! The Game Coordinator ends the CS2 session while the account stays logged on to Steam.

use std::time::Duration;

use oi_core::storage::types::{TransferFailure, TransferState};
use oi_steam::gateway::StorageGateway;
use tokio::time::{Instant, sleep};

use crate::coordinator::Move;
use crate::items::{Item, loose, stored, terminal, unit};
use crate::world::{World, refused, settle};

const UNCONFIRMED: &str = "The Game Coordinator did not confirm the move in time";
const NO_SESSION: &str = "Not connected to the CS2 Game Coordinator";
/// Less than any wait for an answer.
const AT_ONCE: Duration = Duration::from_secs(1);

fn items() -> Vec<Item> {
    vec![
        loose(1),
        loose(2),
        loose(3),
        unit(10, "One"),
        stored(11, 10),
        unit(20, "Two"),
        stored(21, 20),
    ]
}

fn failure(id: &str, name: &str, reason: &str) -> TransferFailure {
    TransferFailure {
        item_id: id.into(),
        name: name.into(),
        reason: reason.into(),
    }
}

/// How the run ended, and that it did not wait for answers that cannot come.
async fn ended(world: &World) -> (u32, Vec<TransferFailure>) {
    let lost_at = Instant::now();
    world.gc.end_session();
    let TransferState::Finished { done, failures, .. } = world.finished().await else {
        unreachable!()
    };
    assert!(lost_at.elapsed() < AT_ONCE, "{:?}", lost_at.elapsed());
    (done, failures)
}

#[tokio::test(start_paused = true)]
async fn a_transfer_ends_with_the_item_in_doubt_and_the_unit_is_read_again() {
    let world = World::ready(items()).await;
    world.gc.rules(|rules| {
        rules.moves = [Move::Confirmed, Move::Unconfirmed].into();
        rules.welcomes = false;
    });
    world.transfer("inventory", "10", &[1, 2, 3]).await.unwrap();
    world.gc.until_asked("add 2").await;
    settle().await;
    let failed = failure("2", "item 2", UNCONFIRMED);
    assert_eq!(ended(&world).await, (1, vec![failed]));
    let count = |world: &World| world.gateway.snapshot().units[0].item_count;
    assert_eq!(count(&world), 2, "what is confirmed");
    assert_eq!(world.contents()[0].1, [11], "as it was last read");

    // Longer than one wait for the session lasts.
    sleep(Duration::from_secs(100)).await;
    world.gc.rules(|rules| rules.welcomes = true);
    world
        .until(|snapshot| snapshot.units[0].item_count == 3)
        .await;
    let snapshot = world.synced().await;
    assert_eq!(snapshot.sync_error, None);
    let mut contents = world.contents()[0].1.clone();
    contents.sort_unstable();
    assert_eq!(contents, [1, 2, 11]);
    assert_eq!(world.loose(), [3]);
    sleep(Duration::from_secs(600)).await;
    assert_eq!(world.gc.count("add"), 2, "nothing is sent again");
    assert_eq!(world.gc.count("load 10"), 1, "and read once");
    assert_eq!(world.gc.count("logon"), 0);
}

#[tokio::test(start_paused = true)]
async fn a_plan_sends_nothing_more_even_when_the_session_is_back() {
    let world = World::ready(items()).await;
    let moves = [Move::Confirmed, Move::Unconfirmed];
    world.gc.rules(|rules| rules.moves = moves.into());
    let plan: [(&str, &str, &[u64]); 2] = [("10", "20", &[11]), ("inventory", "20", &[1, 2])];
    world.plan(&plan).await.unwrap();
    world.gc.until_asked("add 11").await;
    settle().await;
    let in_doubt = format!("{UNCONFIRMED}; the item was left in your inventory");
    let failures = vec![
        failure("11", "item 11", &in_doubt),
        failure("", "Step 2 of 2", NO_SESSION),
    ];
    assert_eq!(ended(&world).await, (0, failures));
    world
        .until(|snapshot| snapshot.units[1].item_count == 2)
        .await;
    world.synced().await;
    assert_eq!(world.contents()[0].1, [0; 0]);
    assert_eq!(world.contents()[1].1, [11, 21]);
    sleep(Duration::from_secs(600)).await;
    assert_eq!(world.gc.count("remove"), 1);
    assert_eq!(world.gc.count("add"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_sync_goes_on_with_the_next_session() {
    let world = World::new(items());
    world.gc.rules(|rules| rules.loads = false);
    world.gateway.ensure_connected();
    world.gc.until_asked("load 10").await;
    world.gc.rules(|rules| rules.loads = true);
    let lost_at = Instant::now();
    world.gc.end_session();
    world.synced().await;
    let took = lost_at.elapsed();
    assert!(took < Duration::from_secs(10), "{took:?}");
    assert_eq!(world.contents().len(), 2);
    assert_eq!(world.gc.count("logon"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_rename_and_an_activation_are_said_to_be_unconfirmed_and_not_repeated() {
    let mut held = items();
    held.push(terminal(70));
    let world = World::ready(held).await;
    world.gc.rules(|rules| {
        rules.renames = false;
        rules.activates = false;
    });
    let renamed = world.gateway.rename_unit("10", "Knives");
    let activated = world.gateway.activate_terminal("70");
    for (asked, done, message) in [
        ("name 10", renamed, "Steam didn't confirm the rename"),
        (
            "activate 70",
            activated,
            "Steam didn't confirm the activation",
        ),
    ] {
        world.gc.until_asked(asked).await;
        settle().await;
        let lost_at = Instant::now();
        world.gc.end_session();
        assert_eq!(refused(done.await), (409, message.into()));
        assert!(lost_at.elapsed() < AT_ONCE);
    }
    sleep(Duration::from_secs(600)).await;
    assert_eq!(world.gc.count("name"), 1);
    assert_eq!(world.gc.count("activate"), 1);
}

#[tokio::test(start_paused = true)]
async fn an_offer_can_be_asked_for_again_in_the_next_session() {
    let active = Item {
        expires: Some(1_800_000_000),
        ..terminal(70)
    };
    let world = World::ready(vec![active]).await;
    world.gc.rules(|rules| rules.offers = false);
    let first = world.gateway.terminal_offer("70");
    world.gc.until_asked("next offer").await;
    settle().await;
    world.gc.end_session();
    let ended = Instant::now();
    let message = "Steam didn't send the offer";
    assert_eq!(refused(first.await), (409, message.into()));
    let waited = ended.elapsed();
    assert!(waited < Duration::from_secs(1), "waited {waited:?}");
    world.gc.rules(|rules| rules.offers = true);
    let offered = world.gateway.terminal_offer("70").await.unwrap();
    assert_eq!(offered[0].id.0, 9_001);
    assert_eq!(world.gc.count("next offer 70 at 0"), 2);
}
