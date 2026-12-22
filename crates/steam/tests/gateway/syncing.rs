use std::time::Duration;

use oi_steam::gateway::StorageGateway;
use tokio::time::sleep;

use crate::items::{loose, stored, terminal, unit};
use crate::world::{World, is_ready, refused, settle};

fn two_units() -> Vec<crate::items::Item> {
    vec![
        loose(1),
        unit(10, "One"),
        stored(11, 10),
        unit(20, "Two"),
        stored(21, 20),
        stored(22, 20),
    ]
}

#[tokio::test(start_paused = true)]
async fn a_refresh_reads_only_units_whose_count_changed() {
    let world = World::ready(two_units()).await;
    sleep(Duration::from_secs(6)).await;
    world.gc.take_log();
    world.gateway.refresh_units(false).await.unwrap();
    assert_eq!(world.gc.take_log(), ["play", "hello"]);

    sleep(Duration::from_secs(6)).await;
    world.gc.take_log();
    world.gc.items(|items| items.push(stored(12, 10)));
    world.gateway.refresh_units(false).await.unwrap();
    assert_eq!(world.gc.take_log(), ["play", "hello", "load 10"]);
    assert_eq!(
        world.contents(),
        [("One".into(), vec![11, 12]), ("Two".into(), vec![21, 22])]
    );

    sleep(Duration::from_secs(6)).await;
    world.gc.take_log();
    world.gateway.refresh_units(true).await.unwrap();
    assert_eq!(world.gc.take_log(), ["play", "hello", "load 10", "load 20"]);
}

#[tokio::test(start_paused = true)]
async fn a_restart_shows_stored_units_at_once_and_skips_unchanged_ones() {
    let mut world = World::ready(two_units()).await;
    world.restart().await;
    world.gc.items(|items| {
        items.retain(|item| item.id != 10 && item.id != 11);
        items.push(unit(30, "Three"));
        items.push(stored(31, 30));
    });
    world.gc.rules(|rules| rules.loads = false);
    world.gc.take_log();
    world.gateway.ensure_connected();
    // The new unit isn't loaded yet, the stored one is there from the start.
    world.until(is_ready).await;
    assert_eq!(world.contents(), [("Two".into(), vec![21, 22])]);
    settle().await;
    assert_eq!(world.gc.take_log(), ["logon", "play", "hello", "load 30"]);
    // The unit that is gone is forgotten.
    assert_eq!(world.store.unit_ids(), ["20"]);
}

#[tokio::test(start_paused = true)]
async fn a_unit_that_does_not_load_does_not_stop_the_others() {
    let world = World::new(two_units());
    world.gc.rules(|rules| rules.loads = false);
    world.gateway.ensure_connected();
    world.until(|snapshot| snapshot.loading_units).await;
    let snapshot = world.until(|snapshot| !snapshot.loading_units).await;
    assert!(is_ready(&snapshot));
    assert!(snapshot.units.iter().all(|unit| !unit.loaded));
    assert_eq!(world.gc.count("load"), 2);
    let transfer = world.transfer("10", "inventory", &[11]).await;
    let message = "That storage unit hasn't finished loading yet";
    assert_eq!(refused(transfer), (409, message.into()));

    world.gc.rules(|rules| rules.loads = true);
    world.gateway.refresh_units(false).await.unwrap();
    assert_eq!(world.contents().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_failing_store_costs_only_the_cache() {
    let world = World::new(two_units());
    *world.store.broken.lock().unwrap() = true;
    world.gateway.ensure_connected();
    world.synced().await;
    assert_eq!(world.contents().len(), 2);
    assert!(world.store.saves.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn placeholders_and_what_a_terminal_offers_are_not_inventory() {
    let offered = stored(71, 70);
    let world = World::ready(vec![
        loose(1),
        loose(0xf000_0000_0000_0007),
        terminal(70),
        offered,
    ])
    .await;
    assert_eq!(world.loose(), [1, 70]);
}

#[tokio::test(start_paused = true)]
async fn renaming_waits_for_the_gc_to_report_the_new_name() {
    let world = World::ready(two_units()).await;
    world.gateway.rename_unit("20", "Knives").await.unwrap();
    assert_eq!(world.gc.take_log(), ["name 20 Knives"]);
    assert_eq!(world.gateway.snapshot().units[1].name, "Knives");
    assert_eq!(world.contents()[1].0, "Knives");

    world.gc.rules(|rules| rules.renames = false);
    let renamed = world.gateway.rename_unit("20", "Other").await;
    let message = "Steam didn't confirm the rename";
    assert_eq!(refused(renamed), (409, message.into()));
    assert_eq!(world.gc.count("name"), 1);
    let unknown = world.gateway.rename_unit("21", "Other").await;
    assert_eq!(refused(unknown), (404, "Storage unit not found".into()));
}
