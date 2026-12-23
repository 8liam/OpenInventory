use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use tokio::sync::mpsc;
use tokio::time::Instant;

use super::*;
use crate::gc::GcConnectionStatus;
use crate::{EResult, SteamEvent};

const U1: ItemId = ItemId(101);
const U2: ItemId = ItemId(102);
const OTHER: ItemId = ItemId(103);

/// What the GC does with one add or remove.
enum Answer {
    Notice(ItemId, u32),
    Silence,
    NotSent,
    /// Steam goes away with the move under way.
    Lost,
    /// The GC session ends with the move under way, and Steam stays.
    SessionLost,
    /// The move is confirmed, and the session ends right after.
    LastNotice(ItemId, u32),
}

type Behaviour = fn(&'static str, ItemId) -> Answer;

/// Answers each add and remove with whatever the test dictates.
struct FakeGc {
    behaviour: Behaviour,
    events: mpsc::UnboundedSender<SteamEvent>,
    calls: Mutex<Vec<String>>,
}

impl FakeGc {
    fn respond(&self, kind: &'static str, unit: ItemId, item: ItemId) -> Result<(), SteamError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("{kind}:{unit}:{item}"));
        let event = match (self.behaviour)(kind, unit) {
            Answer::Notice(unit, kind) => SteamEvent::Gc(GcEvent::Customization {
                kind,
                item_ids: vec![unit],
            }),
            Answer::Silence => return Ok(()),
            Answer::NotSent => return Err(SteamError::NotLoggedOn),
            Answer::SessionLost => session_lost(),
            Answer::LastNotice(unit, kind) => {
                let notice = GcEvent::Customization {
                    kind,
                    item_ids: vec![unit],
                };
                self.events.send(SteamEvent::Gc(notice)).unwrap();
                session_lost()
            }
            Answer::Lost => SteamEvent::Disconnected {
                eresult: EResult::NO_CONNECTION,
            },
        };
        self.events.send(event).unwrap();
        Ok(())
    }
}

fn session_lost() -> SteamEvent {
    SteamEvent::Gc(GcEvent::Disconnected(GcConnectionStatus::NoSession))
}

impl CasketGc for FakeGc {
    fn add_to_casket(&self, unit: ItemId, item: ItemId) -> Result<(), SteamError> {
        self.respond("add", unit, item)
    }

    fn remove_from_casket(&self, unit: ItemId, item: ItemId) -> Result<(), SteamError> {
        self.respond("remove", unit, item)
    }
}

fn ok(kind: &'static str, unit: ItemId) -> Answer {
    Answer::Notice(unit, if kind == "add" { 1013 } else { 1014 })
}

struct Ran {
    outcome: TransferOutcome,
    calls: Vec<String>,
    progress: Vec<u32>,
    seconds: f32,
}

impl Ran {
    fn reasons(&self) -> Vec<&str> {
        let failures = self.outcome.failures.iter();
        failures.map(|failure| failure.reason.as_str()).collect()
    }
}

async fn run_until(
    behaviour: Behaviour,
    from: Place,
    to: Place,
    items: &[u64],
    is_cancelled: &(dyn Fn() -> bool + Sync),
) -> Ran {
    let (sender, receiver) = mpsc::unbounded_channel();
    let gc = FakeGc {
        behaviour,
        events: sender,
        calls: Mutex::default(),
    };
    let progress = Mutex::new(Vec::new());
    let item_ids: Vec<_> = items.iter().map(|id| ItemId(*id)).collect();
    let job = TransferJob {
        gc: &gc,
        from,
        to,
        item_ids: &item_ids,
        name_of: &|id| format!("item-{id}"),
        on_progress: &|done| progress.lock().unwrap().push(done),
        is_cancelled,
    };
    let start = Instant::now();
    let outcome = job.run(&mut TaskEvents::new(receiver)).await;
    Ran {
        outcome,
        calls: gc.calls.into_inner().unwrap(),
        progress: progress.into_inner().unwrap(),
        seconds: start.elapsed().as_secs_f32(),
    }
}

async fn run(behaviour: Behaviour, from: Place, to: Place, items: &[u64]) -> Ran {
    run_until(behaviour, from, to, items, &|| false).await
}

#[tokio::test(start_paused = true)]
async fn adds_inventory_items_to_a_unit_and_confirms_each() {
    let ran = run(ok, Place::Inventory, Place::Unit(U2), &[1, 2]).await;
    assert_eq!(
        ran.outcome,
        TransferOutcome {
            done: 2,
            removed_from_unit: 0,
            added_to_unit: 2,
            failures: vec![],
            cancelled: false,
        }
    );
    assert_eq!(ran.calls, ["add:102:1", "add:102:2"]);
    assert_eq!(ran.progress, [1, 2]);
    assert!((0.6..0.7).contains(&ran.seconds), "{}", ran.seconds);
}

#[tokio::test(start_paused = true)]
async fn moves_unit_to_unit_through_the_inventory_remove_before_add_per_item() {
    let ran = run(ok, Place::Unit(U1), Place::Unit(U2), &[1, 2]).await;
    assert_eq!(ran.outcome.done, 2);
    assert_eq!(
        ran.calls,
        ["remove:101:1", "add:102:1", "remove:101:2", "add:102:2"]
    );
}

#[tokio::test(start_paused = true)]
async fn moves_a_units_items_to_the_inventory_with_a_single_hop() {
    let ran = run(ok, Place::Unit(U1), Place::Inventory, &[9]).await;
    assert_eq!(ran.calls, ["remove:101:9"]);
    assert_eq!(ran.outcome.done, 1);
}

#[tokio::test(start_paused = true)]
async fn stops_on_a_full_destination_and_says_where_the_item_is() {
    let full = |kind, unit| match kind {
        "add" => Answer::Notice(unit, 1011),
        _ => ok(kind, unit),
    };
    let ran = run(full, Place::Unit(U1), Place::Unit(U2), &[1, 2, 3]).await;
    assert_eq!(
        ran.outcome,
        TransferOutcome {
            done: 0,
            removed_from_unit: 1,
            added_to_unit: 0,
            // Does not keep hammering a full unit.
            failures: vec![TransferFailure {
                item_id: "1".into(),
                name: "item-1".into(),
                reason: "The destination storage unit is full; the item was left in your inventory"
                    .into(),
            }],
            cancelled: false,
        }
    );
}

#[tokio::test(start_paused = true)]
async fn stops_on_a_full_inventory_without_touching_the_destination() {
    let full = |_, unit| Answer::Notice(unit, 1015);
    let ran = run(full, Place::Unit(U1), Place::Unit(U2), &[1, 2]).await;
    assert_eq!(ran.reasons(), ["Your inventory is full"]);
    assert_eq!(ran.calls, ["remove:101:1"]);
}

const UNCONFIRMED: &str = "The Game Coordinator did not confirm the move in time";

#[tokio::test(start_paused = true)]
async fn records_a_timeout_when_the_gc_never_answers_and_continues() {
    let ran = run(
        |_, _| Answer::Silence,
        Place::Inventory,
        Place::Unit(U2),
        &[1, 2],
    )
    .await;
    assert_eq!(ran.outcome.done, 0);
    assert_eq!(ran.reasons(), [UNCONFIRMED, UNCONFIRMED]);
    // Nobody knows what became of the first, so it is not asked for again.
    assert_eq!(ran.calls, ["add:102:1", "add:102:2"]);
    assert_eq!(ran.progress, [0, 0]);
    assert!((30.6..30.7).contains(&ran.seconds), "{}", ran.seconds);
}

#[tokio::test(start_paused = true)]
async fn ignores_notifications_for_other_units_and_of_other_kinds() {
    for other in [
        (|_, _| Answer::Notice(OTHER, 1013)) as Behaviour,
        |_, unit| Answer::Notice(unit, 1012),
        |_, unit| Answer::Notice(unit, 1014),
    ] {
        let ran = run(other, Place::Inventory, Place::Unit(U2), &[1]).await;
        assert_eq!(ran.outcome.done, 0);
        assert_eq!(ran.reasons(), [UNCONFIRMED]);
    }
}

#[tokio::test(start_paused = true)]
async fn stops_between_items_when_cancelled() {
    let asked = AtomicU32::new(0);
    let is_cancelled = || asked.fetch_add(1, Ordering::Relaxed) >= 1;
    let ran = run_until(
        ok,
        Place::Inventory,
        Place::Unit(U2),
        &[1, 2, 3],
        &is_cancelled,
    )
    .await;
    assert!(ran.outcome.cancelled);
    assert_eq!(ran.outcome.done, 1);
    assert_eq!(ran.calls, ["add:102:1"]);
}

#[tokio::test(start_paused = true)]
async fn a_lost_connection_ends_it_at_once_and_leaves_the_item_in_doubt() {
    let lost = |kind, unit| match kind {
        "add" => Answer::Lost,
        _ => ok(kind, unit),
    };
    let ran = run(lost, Place::Unit(U1), Place::Unit(U2), &[1, 2]).await;
    assert_eq!(ran.calls, ["remove:101:1", "add:102:1"]);
    assert_eq!(ran.outcome.removed_from_unit, 1);
    let reason = format!("{UNCONFIRMED}; the item was left in your inventory");
    assert_eq!(ran.reasons(), [reason]);
    assert!(ran.seconds < 0.1, "{}", ran.seconds);
}

#[tokio::test(start_paused = true)]
async fn a_lost_session_ends_it_like_a_lost_connection() {
    let lost = |_, _| Answer::SessionLost;
    let ran = run(lost, Place::Inventory, Place::Unit(U2), &[1, 2, 3]).await;
    assert_eq!(ran.calls, ["add:102:1"]);
    assert_eq!(ran.outcome.done, 0);
    assert_eq!(ran.reasons(), [UNCONFIRMED]);
    assert!(ran.seconds < 0.1, "{}", ran.seconds);
}

#[tokio::test(start_paused = true)]
async fn a_session_lost_between_two_items_leaves_the_next_unsent() {
    let last = |_, unit| Answer::LastNotice(unit, 1013);
    let ran = run(last, Place::Inventory, Place::Unit(U2), &[1, 2, 3]).await;
    assert_eq!(ran.calls, ["add:102:1"]);
    assert_eq!(ran.outcome.done, 1);
    assert_eq!(ran.reasons(), ["Not connected to the CS2 Game Coordinator"]);
}

#[tokio::test(start_paused = true)]
async fn a_move_that_could_not_be_sent_says_so_and_ends_it() {
    let ran = run(
        |_, _| Answer::NotSent,
        Place::Inventory,
        Place::Unit(U2),
        &[1, 2],
    )
    .await;
    assert_eq!(ran.reasons(), ["Not connected to Steam."]);
    assert_eq!(ran.calls, ["add:102:1"]);
}
