//! What Steam says too late, or never, about a Terminal. Nothing here is in the TypeScript, which
//! takes any answer for the one it waits for.

use std::sync::Arc;
use std::time::Duration;

use oi_steam::GcItem;
use oi_steam::gateway::{StorageGateway, UserFacingError};
use tokio::time::{sleep, timeout};

use crate::coordinator::LOADED;
use crate::items::{Item, loose, terminal};
use crate::world::{World, refused, settle};

const UNLOCKED: u32 = 1007;
const UNCONFIRMED: &str = "Steam didn't send the offer";
const CHANGED: &str =
    "This Terminal has a different offer now, so nothing was given up. Look at that one first.";
const PENDING: &str = "Steam hasn't answered the last request for an offer yet, so nothing was \
    sent. Try again in a minute.";

fn conflict(message: &str) -> (u16, String) {
    (409, message.to_owned())
}

/// Terminal 70 has the offer 71 on the table, and the app has seen it.
async fn offering() -> World {
    let active = Item {
        expires: Some(1_800_000_000),
        points: Some(2),
        ..terminal(70)
    };
    let offer = Item {
        inside: Some(70),
        ..loose(71)
    };
    let world = World::ready(vec![active, offer]).await;
    world.gateway.terminal_offer("70").await.unwrap();
    world.gc.take_log();
    world
}

/// The same after a request for the next offer that Steam left without an answer.
async fn unanswered() -> World {
    let world = offering().await;
    world.gc.rules(|rules| rules.offers = false);
    let next = give_up(&world, "71").await;
    assert_eq!(refused(next), conflict(UNCONFIRMED));
    assert_eq!(world.gc.take_log(), ["next offer 70 at 2"]);
    world.gc.rules(|rules| rules.offers = true);
    world
}

async fn give_up(world: &World, offer: &str) -> Result<Vec<Arc<GcItem>>, UserFacingError> {
    world.gateway.request_next_offer("70", Some(offer)).await
}

fn newest(offered: Result<Vec<Arc<GcItem>>, UserFacingError>) -> u64 {
    offered.unwrap()[0].id.0
}

#[tokio::test(start_paused = true)]
async fn only_the_offer_on_the_table_is_given_up() {
    let world = offering().await;
    for other in ["70", "72", "nope"] {
        assert_eq!(refused(give_up(&world, other).await), conflict(CHANGED));
    }
    assert_eq!(world.gc.take_log(), [""; 0]);
    assert_eq!(newest(give_up(&world, "71").await), 9_001);
    assert_eq!(refused(give_up(&world, "71").await), conflict(CHANGED));
    assert_eq!(world.gc.take_log(), ["next offer 70 at 2"]);
}

#[tokio::test(start_paused = true)]
async fn an_offer_that_comes_late_is_not_skipped() {
    let world = unanswered().await;
    // Steam may still act on the first request, so there is no second one.
    assert_eq!(refused(give_up(&world, "71").await), conflict(PENDING));
    assert_eq!(world.gc.take_log(), [""; 0]);
    // It has, and the user has not seen what came.
    world.gc.make_offer(70, 1);
    settle().await;
    assert_eq!(refused(give_up(&world, "71").await), conflict(CHANGED));
    assert_eq!(world.gc.take_log(), [""; 0]);
    assert_eq!(newest(give_up(&world, "9001").await), 9_002);
    assert_eq!(world.gc.take_log(), ["next offer 70 at 1"]);
}

#[tokio::test(start_paused = true)]
async fn items_alone_do_not_end_the_wait() {
    let world = unanswered().await;
    // The offer is there, but Steam has not said yet that this is all of it.
    world.gc.put_offer(70, 1);
    settle().await;
    let offered = world.gateway.terminal_offer("70").await;
    assert_eq!(newest(offered), 9_001);
    assert_eq!(refused(give_up(&world, "9001").await), conflict(PENDING));
    world.gc.notice(70, LOADED);
    settle().await;
    assert_eq!(world.gc.take_log(), [""; 0]);
    assert_eq!(newest(give_up(&world, "9001").await), 9_002);
}

#[tokio::test(start_paused = true)]
async fn news_of_another_terminal_does_not_end_the_wait() {
    let world = unanswered().await;
    world.gc.notice(80, LOADED);
    world.gc.notice(70, UNLOCKED);
    settle().await;
    assert_eq!(refused(give_up(&world, "71").await), conflict(PENDING));
}

#[tokio::test(start_paused = true)]
async fn a_new_session_ends_the_wait() {
    let world = unanswered().await;
    sleep(Duration::from_secs(60)).await;
    assert_eq!(world.gc.take_log(), ["stop"]);
    assert_eq!(newest(give_up(&world, "71").await), 9_001);
    let sent = ["play", "hello", "show offer 70 at 2", "next offer 70 at 2"];
    assert_eq!(world.gc.take_log(), sent);
}

#[tokio::test(start_paused = true)]
async fn a_new_session_shows_what_came_in_the_meantime() {
    let world = unanswered().await;
    sleep(Duration::from_secs(60)).await;
    world.gc.items(|items| {
        items[0].points = Some(1);
        items.push(Item {
            inside: Some(70),
            ..loose(72)
        });
    });
    assert_eq!(refused(give_up(&world, "71").await), conflict(CHANGED));
    assert_eq!(world.gc.count("next offer"), 0);
    assert_eq!(newest(give_up(&world, "72").await), 9_001);
    assert_eq!(world.gc.count("next offer 70 at 1"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_dropped_connection_ends_the_wait_once_the_inventory_is_back() {
    let world = offering().await;
    world.gc.rules(|rules| rules.offers = false);
    let next = world.gateway.request_next_offer("70", Some("71"));
    settle().await;
    assert_eq!(world.gc.count("next offer"), 1);
    world.gc.hang_up();
    assert_eq!(refused(next.await), conflict(UNCONFIRMED));
    sleep(Duration::from_secs(300)).await;
    // Nobody asks again but the user.
    assert_eq!(world.gc.count("next offer"), 1);
    world.gc.rules(|rules| rules.offers = true);
    assert_eq!(newest(give_up(&world, "71").await), 9_001);
    assert_eq!(world.gc.count("next offer"), 2);
}

/// An active Terminal 70 whose first offer was asked for and did not come.
async fn without_first_offer() -> World {
    let active = Item {
        expires: Some(1_800_000_000),
        ..terminal(70)
    };
    let world = World::ready(vec![active]).await;
    world.gc.rules(|rules| rules.offers = false);
    let first = world.gateway.terminal_offer("70").await;
    assert_eq!(refused(first), conflict(UNCONFIRMED));
    assert_eq!(world.gc.take_log(), ["next offer 70 at 0"]);
    world.gc.rules(|rules| rules.offers = true);
    world
}

/// There is no offer to load here, so only the session itself can end the wait.
#[tokio::test(start_paused = true)]
async fn a_new_session_ends_the_wait_for_a_first_offer() {
    let world = without_first_offer().await;
    sleep(Duration::from_secs(60)).await;
    assert_eq!(world.gc.take_log(), ["stop"]);
    assert_eq!(newest(world.gateway.terminal_offer("70").await), 9_001);
    let sent = ["play", "hello", "next offer 70 at 0"];
    assert_eq!(world.gc.take_log(), sent);
}

#[tokio::test(start_paused = true)]
async fn the_first_offer_is_not_skipped_either() {
    let world = without_first_offer().await;
    let again = world.gateway.terminal_offer("70").await;
    assert_eq!(refused(again), conflict(PENDING));
    assert_eq!(world.gc.take_log(), [""; 0]);
    world.gc.make_offer(70, 3);
    settle().await;
    assert_eq!(newest(world.gateway.terminal_offer("70").await), 9_001);
    assert_eq!(world.gc.take_log(), [""; 0]);
}

#[tokio::test(start_paused = true)]
async fn a_late_notice_about_one_terminal_does_not_confirm_another() {
    let world = World::ready(vec![terminal(70), terminal(71)]).await;
    world.gc.rules(|rules| rules.activates = false);
    let message = "Steam didn't confirm the activation";
    let first = world.gateway.activate_terminal("70").await;
    assert_eq!(refused(first), conflict(message));
    let mut second = world.gateway.activate_terminal("71");
    settle().await;
    assert_eq!(world.gc.take_log(), ["activate 70", "activate 71"]);
    world.gc.notice(70, UNLOCKED);
    let early = timeout(Duration::from_secs(5), &mut second).await;
    assert!(early.is_err(), "confirmed by the wrong Terminal: {early:?}");
    world.gc.notice(71, UNLOCKED);
    second.await.unwrap();
}

/// Nothing documents which items an unlock names, so an id we do not know settles nothing against
/// it.
#[tokio::test(start_paused = true)]
async fn a_notice_that_names_nothing_we_hold_still_confirms() {
    let world = World::ready(vec![terminal(70), terminal(71)]).await;
    world.gc.rules(|rules| rules.activates = false);
    let activating = world.gateway.activate_terminal("70");
    settle().await;
    world.gc.notice(555, UNLOCKED);
    activating.await.unwrap();
}
