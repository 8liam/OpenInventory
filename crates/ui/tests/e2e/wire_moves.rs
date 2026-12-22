//! Moves of items through the real gateway: what the Game Coordinator was asked to add to a unit
//! and to remove from one, item by item, and that nothing was asked twice.
//!
//! Time is real here. A move Steam never confirms takes the gateway's fifteen seconds, which is
//! also the window in which a test stops a transfer or cuts the connection.

use super::Running;
use super::wire::{is_synced, start};
use crate::coordinator::{Move, TOO_FULL};
use crate::items::{Item, loose, stored, unit};
use gpui::TestAppContext;
use oi_core::storage::config::storage_api::TRANSFER;
use oi_core::storage::types::{AppSnapshot, TransferFailure, TransferState};
use serde_json::{Value, json};

pub const PLAY: u64 = 40_000_000_001;
pub const SPARE: u64 = 40_000_000_002;
pub const AWP: u64 = 41_000_000_101;
const M4A4: u64 = 41_000_000_102;
const AUG: u64 = 41_000_000_103;
pub const MP7: u64 = 41_000_000_201;
pub const MP9: u64 = 41_000_000_202;
const INTO_PLAY: &str = "Play skins (2/1000)";

fn weapon(def_index: u32, item: Item) -> Item {
    Item { def_index, ..item }
}

/// Three weapons in the inventory, two in the unit Play skins, and the unit Spare with nothing.
pub fn holdings() -> Vec<Item> {
    vec![
        unit(PLAY, "Play skins"),
        unit(SPARE, "Spare"),
        weapon(9, loose(AWP)),
        weapon(16, loose(M4A4)),
        weapon(8, loose(AUG)),
        weapon(33, stored(MP7, PLAY)),
        weapon(34, stored(MP9, PLAY)),
    ]
}

fn transfer(state: &AppSnapshot) -> &TransferState {
    &state.accounts[0].snapshot.transfer
}

/// A failure as the bar words it.
fn said(failure: &TransferFailure) -> String {
    format!("{}: {}", failure.name, failure.reason)
}

fn held_by_play(state: &AppSnapshot) -> Option<u32> {
    let unit = state.accounts[0].snapshot.units.first()?;
    Some(unit.item_count)
}

pub fn has_finished(state: &AppSnapshot) -> bool {
    matches!(transfer(state), TransferState::Finished { .. })
}

/// What the page asked the server to move, request by request.
fn posted(app: &Running) -> Vec<Value> {
    let bodies = app.host.posted_to(TRANSFER).into_iter();
    bodies
        .map(|body| serde_json::from_str(&body).unwrap())
        .collect()
}

fn adds(items: &[u64], unit: u64) -> Vec<String> {
    let adds = items.iter().map(|item| format!("add {item} to {unit}"));
    adds.collect()
}

/// How many items each unit holds, as the server says and as the database has it.
pub fn counts(app: &Running) -> (Vec<(String, u32)>, Vec<String>) {
    let state = app.host.shown().unwrap();
    let units = state.accounts[0].snapshot.units.iter();
    let said = units.map(|unit| (unit.name.clone(), unit.item_count));
    let kept = "SELECT unit_id || ':' || item_count FROM unit_contents ORDER BY unit_id";
    (said.collect(), app.world.column(kept))
}

/// The Items page with these weapons ticked and the question about moving them to Play skins.
fn ask_to_move_in(names: &[&str], cx: &mut TestAppContext) -> Running {
    let mut app = start(holdings(), cx);
    app.open_items();
    for name in names {
        app.click(name);
    }
    app.click("Choose destination");
    app.click(INTO_PLAY);
    app.click("Move");
    let count = names.len();
    let question = format!("Move {count} items from Inventory to Play skins?");
    app.shows(&[&question]);
    assert_eq!(app.world.wire().spent(), [""; 0]);
    app
}

#[gpui::test]
fn items_ticked_in_the_list_are_added_to_the_unit_once_each_and_in_order(cx: &mut TestAppContext) {
    let mut app = ask_to_move_in(&["AWP", "M4A4"], cx);
    app.click("Confirm move");
    app.until(has_finished);
    app.shows(&["Moved 2 of 2 to Play skins", "Dismiss"]);
    let asked = posted(&app);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0]["from"], "inventory");
    assert_eq!(asked[0]["to"], PLAY.to_string());
    let mut ids = asked[0]["itemIds"].as_array().unwrap().clone();
    // The Coordinator got them in the order the page named them, and nothing else that spends.
    let named: Vec<u64> = ids
        .iter()
        .map(|id| id.as_str().unwrap().parse().unwrap())
        .collect();
    assert_eq!(app.world.wire().spent(), adds(&named, PLAY));
    ids.sort_by_key(|id| id.as_str().map(str::to_owned));
    assert_eq!(ids, [json!(AWP.to_string()), json!(M4A4.to_string())]);
    let (said, kept) = counts(&app);
    assert_eq!(
        said,
        [("Play skins".to_owned(), 4), ("Spare".to_owned(), 0)]
    );
    assert_eq!(kept[0], format!("{PLAY}:4"));
    // The one that was not ticked is still in the inventory.
    app.click("Dismiss");
    app.shows(&["AUG"]);
}

#[gpui::test]
fn an_item_leaves_a_unit_for_the_inventory_and_another_goes_on_to_a_second_unit(
    cx: &mut TestAppContext,
) {
    let mut app = start(holdings(), cx);
    app.click("Storage");
    app.click("Play skins");
    app.click("MP7");
    app.click("Choose destination");
    app.click("Inventory");
    app.click("Move");
    app.shows(&["Move 1 item from Play skins to Inventory?"]);
    app.click("Confirm move");
    app.until(has_finished);
    let out = format!("remove {MP7} from {PLAY}");
    assert_eq!(app.world.wire().spent(), [out.as_str()]);
    app.click("Dismiss");

    app.click("MP9");
    app.click("Choose destination");
    app.click("Spare (0/1000)");
    app.click("Move");
    app.shows(&[
        "Move 1 item from Play skins to Spare?",
        "Unit-to-unit moves pass through your inventory, one item at a time.",
    ]);
    app.click("Confirm move");
    app.until(|state| has_finished(state) && is_synced(state));
    // Out of the first unit and only then into the second.
    let through = [
        out,
        format!("remove {MP9} from {PLAY}"),
        format!("add {MP9} to {SPARE}"),
    ];
    assert_eq!(app.world.wire().spent(), through);
    assert_eq!(posted(&app).len(), 2);
    let (said, _) = counts(&app);
    assert_eq!(
        said,
        [("Play skins".to_owned(), 0), ("Spare".to_owned(), 1)]
    );
}

/// The second of three is under way when the user stops. It is the last one Steam hears of.
#[gpui::test]
fn a_transfer_stopped_midway_sends_nothing_more_and_keeps_what_moved(cx: &mut TestAppContext) {
    let mut app = ask_to_move_in(&["AWP", "M4A4", "AUG"], cx);
    let slow = [Move::Confirmed, Move::Unconfirmed];
    app.world
        .wire()
        .gc()
        .rules(|rules| rules.moves = slow.into());
    app.click("Confirm move");
    app.world.wire().until_asked_times("add", 2);
    app.sync();
    app.click("Cancel");
    app.shows(&["Stopping after this item\u{2026}"]);
    let state = app.until(has_finished);
    let TransferState::Finished {
        total, cancelled, ..
    } = transfer(&state)
    else {
        unreachable!()
    };
    assert_eq!((*total, *cancelled), (3, true));
    app.shows(&["Moved 1 of 3 to Play skins \u{b7} Cancelled.", "Dismiss"]);
    let sent = app.world.wire().spent();
    assert_eq!(sent.len(), 2, "{sent:?}");
    // Steam heard of the first two and the third never left the inventory.
    let named = &posted(&app)[0]["itemIds"];
    let third = named[2].as_str().unwrap();
    assert!(sent.iter().all(|sent| !sent.contains(third)), "{sent:?}");
    assert_eq!(posted(&app).len(), 1);
}

/// Steam goes while the Coordinator has the first item and has not confirmed it.
#[gpui::test]
fn a_connection_lost_during_a_move_sends_no_item_a_second_time(cx: &mut TestAppContext) {
    let mut app = ask_to_move_in(&["AWP", "M4A4"], cx);
    let silent = [Move::Unconfirmed];
    app.world
        .wire()
        .gc()
        .rules(|rules| rules.moves = silent.into());
    app.click("Confirm move");
    app.world.wire().until_asked("add");
    app.world.wire().gc().hang_up();
    let state = app.until(has_finished);
    let TransferState::Finished { done, failures, .. } = transfer(&state) else {
        unreachable!()
    };
    // The one that was on its way is said, and the next was never sent.
    assert_eq!((*done, failures.len()), (0, 1), "{failures:?}");
    let named = &posted(&app)[0]["itemIds"];
    assert_eq!(failures[0].item_id, named[0].as_str().unwrap());
    let first: u64 = failures[0].item_id.parse().unwrap();
    assert_eq!(app.world.wire().spent(), adds(&[first], PLAY));

    // The account signs on again by itself. Like the TypeScript server it does not read the
    // units again after that, so the screen has the old count until the user asks.
    app.world.wire().until_asked_times("logon", 2);
    app.until(is_synced);
    app.click("Dismiss");
    app.click("Storage");
    app.click("Reload units");
    // Steam did move the item it never confirmed, and now the app says so.
    app.until(|state| is_synced(state) && held_by_play(state) == Some(3));
    assert_eq!(app.world.wire().asked("logon").len(), 2);
    assert_eq!(app.world.wire().spent(), adds(&[first], PLAY));
    assert_eq!(posted(&app).len(), 1);
}

#[gpui::test]
fn a_move_steam_never_confirms_is_said_and_not_sent_again(cx: &mut TestAppContext) {
    let mut app = ask_to_move_in(&["AWP", "M4A4"], cx);
    let silent = [Move::Unconfirmed];
    app.world
        .wire()
        .gc()
        .rules(|rules| rules.moves = silent.into());
    app.click("Confirm move");
    let state = app.until(has_finished);
    let TransferState::Finished { done, failures, .. } = transfer(&state) else {
        unreachable!()
    };
    assert_eq!((*done, failures.len()), (1, 1), "{failures:?}");
    app.shows(&["Moved 1 of 2 to Play skins", &said(&failures[0])]);
    let sent = app.world.wire().spent();
    let named: Vec<u64> = posted(&app)[0]["itemIds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().parse().unwrap())
        .collect();
    assert_eq!(sent, adds(&named, PLAY));
}

#[gpui::test]
fn a_unit_that_fills_up_ends_the_transfer_with_the_rest_unsent(cx: &mut TestAppContext) {
    let mut app = ask_to_move_in(&["AWP", "M4A4"], cx);
    let full = [Move::Refused(TOO_FULL)];
    app.world
        .wire()
        .gc()
        .rules(|rules| rules.moves = full.into());
    app.click("Confirm move");
    let state = app.until(has_finished);
    let TransferState::Finished { done, failures, .. } = transfer(&state) else {
        unreachable!()
    };
    assert_eq!((*done, failures.len()), (0, 1), "{failures:?}");
    app.shows(&["Moved 0 of 2 to Play skins", &said(&failures[0])]);
    let sent = app.world.wire().spent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    let (said, _) = counts(&app);
    assert_eq!(said[0], ("Play skins".to_owned(), 2));
}
