use oi_core::storage::types::{PlanProgress, TransferFailure, TransferState};
use oi_steam::gateway::StorageGateway;
use std::time::Duration;
use tokio::time::{Instant, sleep};

use crate::coordinator::{Move, TOO_FULL};
use crate::items::{Item, loose, stored, unit};
use crate::world::{World, refused};

const UNCONFIRMED: &str = "The Game Coordinator did not confirm the move in time";

fn items() -> Vec<Item> {
    vec![
        loose(1),
        loose(2),
        loose(3),
        unit(10, "One"),
        stored(11, 10),
        stored(12, 10),
        unit(20, "Two"),
        stored(21, 20),
    ]
}

fn failure(id: u64, reason: impl Into<String>) -> TransferFailure {
    TransferFailure {
        item_id: id.to_string(),
        name: format!("item {id}"),
        reason: reason.into(),
    }
}

fn counts(world: &World) -> Vec<u32> {
    let units = world.gateway.snapshot().units;
    units.iter().map(|unit| unit.item_count).collect()
}

#[tokio::test(start_paused = true)]
async fn moves_items_into_a_unit_and_reads_it_again() {
    let world = World::ready(items()).await;
    world.transfer("inventory", "10", &[1, 2, 1]).await.unwrap();
    let TransferState::Running { total: 2, .. } = world.gateway.snapshot().transfer else {
        panic!()
    };
    assert_eq!(
        world.finished().await,
        TransferState::Finished {
            total: 2,
            done: 2,
            from_name: "Inventory".into(),
            to_name: "One".into(),
            cancelled: false,
            failures: vec![],
            plan: None,
        }
    );
    let log = world.gc.take_log();
    assert_eq!(log[..2], ["add 1 to 10", "add 2 to 10"]);
    assert!(log[2..].iter().all(|entry| entry == "load 10"), "{log:?}");
    assert_eq!(world.loose(), [3]);
    let contents = world.contents();
    let mut one = contents[0].1.clone();
    one.sort_unstable();
    assert_eq!(one, [1, 2, 11, 12]);
    assert_eq!(counts(&world), [4, 1]);
    assert_eq!(world.store.saves.lock().unwrap().last().unwrap(), "10:4");

    world.gateway.dismiss_transfer();
    assert_eq!(world.gateway.snapshot().transfer, TransferState::Idle);
}

#[tokio::test(start_paused = true)]
async fn moves_between_units_through_the_inventory() {
    let world = World::ready(items()).await;
    world.transfer("10", "20", &[12]).await.unwrap();
    world.finished().await;
    let log = world.gc.take_log();
    assert_eq!(log[..2], ["remove 12 from 10", "add 12 to 20"]);
    assert_eq!(counts(&world), [1, 2]);
    let mut contents = world.contents();
    contents[1].1.sort_unstable();
    assert_eq!(
        contents,
        [("One".into(), vec![11]), ("Two".into(), vec![12, 21])]
    );
}

#[tokio::test(start_paused = true)]
async fn an_unconfirmed_move_is_reported_and_never_sent_again() {
    let world = World::ready(items()).await;
    world
        .gc
        .rules(|rules| rules.moves = [Move::Unconfirmed].into());
    let start = Instant::now();
    world.transfer("inventory", "10", &[1, 2]).await.unwrap();
    let TransferState::Finished { done, failures, .. } = world.finished().await else {
        unreachable!()
    };
    assert_eq!(done, 1);
    assert_eq!(failures, [failure(1, UNCONFIRMED)]);
    assert!(start.elapsed() >= Duration::from_secs(15));
    sleep(Duration::from_secs(120)).await;
    assert_eq!(world.gc.count("add 1 "), 1);
    assert_eq!(world.gc.count("add 2 "), 1);
}

#[tokio::test(start_paused = true)]
async fn a_full_unit_stops_the_transfer() {
    let world = World::ready(items()).await;
    let rules = [Move::Confirmed, Move::Refused(TOO_FULL)];
    world.gc.rules(|gc| gc.moves = rules.into());
    world.transfer("10", "20", &[11, 12]).await.unwrap();
    let TransferState::Finished { done, failures, .. } = world.finished().await else {
        unreachable!()
    };
    assert_eq!(done, 0);
    let reason = "The destination storage unit is full; the item was left in your inventory";
    assert_eq!(failures, [failure(11, reason)]);
    assert_eq!(world.gc.count("remove"), 1);
    assert_eq!(counts(&world), [1, 1]);
    assert_eq!(world.loose(), [1, 2, 3, 11]);
}

#[tokio::test(start_paused = true)]
async fn checks_a_transfer_before_it_starts() {
    let world = World::ready(items()).await;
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
            &[11],
            (400, "Source and destination are the same"),
        ),
        ("inventory", "99", &[1], (404, "Storage unit not found")),
        ("inventory", "10", &[1, 11], (409, missing)),
        ("10", "inventory", &[1], (409, missing)),
    ] {
        let (status, message) = refused(world.transfer(from, to, items).await);
        assert_eq!((status, message.as_str()), expected);
    }
    assert_eq!(world.gateway.snapshot().transfer, TransferState::Idle);
    assert_eq!(world.gc.take_log(), [""; 0]);
}

#[tokio::test(start_paused = true)]
async fn a_unit_never_gets_more_than_it_can_hold() {
    let mut held = vec![loose(1), loose(2), unit(10, "One")];
    held.extend((0..999).map(|id| stored(1_000 + id, 10)));
    let world = World::ready(held).await;
    let refusal = refused(world.transfer("inventory", "10", &[1, 2]).await);
    assert_eq!(refusal, (400, "One can hold 1 more items".into()));
    world.transfer("inventory", "10", &[1]).await.unwrap();
    world.finished().await;
    let refusal = refused(world.transfer("inventory", "10", &[2]).await);
    assert_eq!(refusal, (400, "One can hold 0 more items".into()));
}

#[tokio::test(start_paused = true)]
async fn runs_a_plan_and_reports_steps_that_went_stale() {
    let world = World::ready(items()).await;
    // The first step takes item 11 along, so the second finds it gone.
    let plan: [(&str, &str, &[u64]); 3] = [
        ("10", "inventory", &[11]),
        ("10", "20", &[11, 12]),
        ("inventory", "20", &[1]),
    ];
    world.plan(&plan).await.unwrap();
    let TransferState::Running { total, plan, .. } = world.gateway.snapshot().transfer else {
        panic!()
    };
    assert_eq!((total, plan), (4, Some(PlanProgress { step: 1, steps: 3 })));
    let stale = "Some of those items are no longer in the source. Refresh and try again.";
    assert_eq!(
        world.finished().await,
        TransferState::Finished {
            total: 4,
            done: 2,
            from_name: "Inventory".into(),
            to_name: "Two".into(),
            cancelled: false,
            failures: vec![TransferFailure {
                item_id: String::new(),
                name: "Step 2 of 3".into(),
                reason: stale.into(),
            }],
            plan: Some(PlanProgress { step: 3, steps: 3 }),
        }
    );
    assert_eq!(world.gc.count("remove 11 "), 1);
    assert_eq!(world.gc.count("remove 12 "), 0);

    let bad = world.plan(&[("10", "10", &[12])]).await;
    let same = "Source and destination are the same";
    assert_eq!(refused(bad), (400, same.into()));
    assert_eq!(
        refused(world.plan(&[]).await),
        (400, "The plan has no steps".into())
    );
}

#[tokio::test(start_paused = true)]
async fn cancelling_a_plan_ends_it_after_the_item_under_way() {
    let world = World::ready(items()).await;
    let plan: [(&str, &str, &[u64]); 2] = [("inventory", "10", &[1, 2]), ("inventory", "20", &[3])];
    world.plan(&plan).await.unwrap();
    world
        .until(|snapshot| matches!(snapshot.transfer, TransferState::Running { done: 1, .. }))
        .await;
    world.gateway.cancel_transfer();
    let TransferState::Finished {
        done,
        cancelled,
        failures,
        total,
        to_name,
        ..
    } = world.finished().await
    else {
        unreachable!()
    };
    assert_eq!((total, done, cancelled, failures), (3, 1, true, vec![]));
    assert_eq!(to_name, "One", "the second step never started");
    assert_eq!(world.gc.count("add"), 1);
    assert_eq!(counts(&world), [3, 1], "what did move is counted");

    // The next one starts afresh.
    world.transfer("inventory", "20", &[3]).await.unwrap();
    world
        .until(|snapshot| {
            matches!(
                snapshot.transfer,
                TransferState::Finished {
                    done: 1,
                    cancelled: false,
                    ..
                }
            )
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_transfer_that_gets_no_session_says_why() {
    let world = World::ready(items()).await;
    sleep(Duration::from_secs(6)).await;
    world.gc.rules(|rules| rules.welcomes = false);
    let silent = "The CS2 Game Coordinator didn't respond in time.";
    let plan: [(&str, &str, &[u64]); 1] = [("inventory", "10", &[1])];
    for name in ["Transfer", "Plan"] {
        if name == "Plan" {
            world.plan(&plan).await.unwrap();
        } else {
            world.transfer("inventory", "10", &[1]).await.unwrap();
        }
        let TransferState::Finished {
            done: 0, failures, ..
        } = world.finished().await
        else {
            panic!()
        };
        let expected = TransferFailure {
            item_id: String::new(),
            name: name.into(),
            reason: silent.into(),
        };
        assert_eq!(failures, [expected]);
        world.gateway.dismiss_transfer();
    }
    assert_eq!(world.gc.count("add"), 0);
}

#[tokio::test(start_paused = true)]
async fn counts_what_moved_even_when_the_unit_can_not_be_read_again() {
    let world = World::ready(items()).await;
    world.gc.rules(|rules| {
        rules.counts = false;
        rules.loads = false;
    });
    world.transfer("inventory", "20", &[1]).await.unwrap();
    world.finished().await;
    assert_eq!(counts(&world), [2, 2]);
    // The next refresh sees that what we have is out of date.
    world.gc.rules(|rules| rules.loads = true);
    sleep(Duration::from_secs(6)).await;
    world.gateway.refresh_units(false).await.unwrap();
    assert_eq!(world.contents()[1].1, [1, 21]);
}
