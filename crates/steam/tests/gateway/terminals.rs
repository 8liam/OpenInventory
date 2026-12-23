use std::time::Duration;

use oi_steam::gateway::StorageGateway;
use tokio::time::sleep;

use crate::items::{Item, loose, terminal};
use crate::world::{World, refused, settle};

fn active(points: Option<u32>) -> Item {
    Item {
        expires: Some(1_800_000_000),
        points,
        ..terminal(70)
    }
}

fn ids(offer: &[std::sync::Arc<oi_steam::GcItem>]) -> Vec<u64> {
    offer.iter().map(|item| item.id.0).collect()
}

#[tokio::test(start_paused = true)]
async fn opens_a_terminal_and_walks_through_its_offers() {
    let world = World::ready(vec![terminal(70)]).await;
    world.gateway.activate_terminal("70").await.unwrap();
    assert_eq!(world.gc.take_log(), ["activate 70"]);

    let no_offer = world.gateway.request_next_offer("70", None).await;
    let message = "This Terminal has no offer yet";
    assert_eq!(refused(no_offer), (409, message.into()));

    let first = world.gateway.terminal_offer("70").await.unwrap();
    assert_eq!(ids(&first), [9_001]);
    assert_eq!(world.gc.take_log(), ["next offer 70 at 0"]);
    // Looking again asks nobody.
    let again = world.gateway.terminal_offer("70").await.unwrap();
    assert_eq!(ids(&again), [9_001]);
    assert_eq!(world.gc.take_log(), [""; 0]);

    let next = world.gateway.request_next_offer("70", None).await.unwrap();
    assert_eq!(ids(&next), [9_002, 9_001], "the newest first");
    assert_eq!(world.gc.take_log(), ["next offer 70 at 3"]);
}

#[tokio::test(start_paused = true)]
async fn a_new_session_only_loads_the_offer_that_is_already_there() {
    let offered = Item {
        inside: Some(70),
        ..loose(71)
    };
    let world = World::ready(vec![active(Some(2)), offered]).await;
    let offer = world.gateway.terminal_offer("70").await.unwrap();
    assert_eq!(ids(&offer), [71]);
    assert_eq!(world.gc.take_log(), ["show offer 70 at 2"]);
}

#[tokio::test(start_paused = true)]
async fn nothing_that_can_not_be_undone_is_ever_sent_twice() {
    let world = World::ready(vec![terminal(70)]).await;
    world.gc.rules(|rules| {
        rules.activates = false;
        rules.offers = false;
    });
    let activated = world.gateway.activate_terminal("70").await;
    let message = "Steam didn't confirm the activation";
    assert_eq!(refused(activated), (409, message.into()));
    let offer = world.gateway.terminal_offer("70").await;
    let message = "Steam didn't send the offer";
    assert_eq!(refused(offer), (409, message.into()));
    sleep(Duration::from_secs(300)).await;
    assert_eq!(
        world.gc.take_log(),
        ["activate 70", "next offer 70 at 0", "stop"]
    );

    let world = World::ready(vec![active(Some(2))]).await;
    world.gc.rules(|rules| rules.offers = false);
    let next = world.gateway.request_next_offer("70", None).await;
    assert_eq!(refused(next), (409, message.into()));
    sleep(Duration::from_secs(300)).await;
    assert_eq!(world.gc.take_log(), ["next offer 70 at 2", "stop"]);
}

#[tokio::test(start_paused = true)]
async fn an_activation_cut_short_is_not_repeated_after_the_relogin() {
    let world = World::ready(vec![terminal(70)]).await;
    world.gc.rules(|rules| rules.activates = false);
    let activating = world.gateway.activate_terminal("70");
    settle().await;
    assert_eq!(world.gc.count("activate"), 1);
    world.gc.hang_up();
    let message = "Steam didn't confirm the activation";
    assert_eq!(refused(activating.await), (409, message.into()));
    sleep(Duration::from_secs(300)).await;
    assert_eq!(world.gc.count("logon"), 1);
    assert_eq!(world.gc.count("activate"), 1);
}

#[tokio::test(start_paused = true)]
async fn refuses_what_a_terminal_can_not_do() {
    let world = World::ready(vec![active(Some(4_294_967_291))]).await;
    let next = world.gateway.request_next_offer("70", None).await;
    assert_eq!(refused(next), (409, "This is the final offer".into()));
    let activated = world.gateway.activate_terminal("70").await;
    let message = "That Terminal is already active";
    assert_eq!(refused(activated), (409, message.into()));
    let unknown = (404, "Terminal not found in your inventory".to_owned());
    for id in ["71", "070", "", "nope"] {
        assert_eq!(refused(world.gateway.activate_terminal(id).await), unknown);
        assert_eq!(refused(world.gateway.terminal_offer(id).await), unknown);
    }
    assert_eq!(world.gc.take_log(), [""; 0]);
}
