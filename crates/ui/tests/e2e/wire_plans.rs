//! An organiser plan and a new name for a unit, through the real gateway: the Game Coordinator is
//! asked for what the user confirmed and for nothing else.

use super::Running;
use super::wire::{is_synced, start};
use super::wire_moves::{AWP, MP7, MP9, PLAY, SPARE, counts, has_finished, holdings};
use crate::goldens::RECORDED;
use crate::items::{Item, encode, loose};
use gpui::TestAppContext;
use oi_core::organiser::rules::rules_storage_key;
use oi_core::storage::config::storage_api::{RENAME_UNIT, TRANSFER, TRANSFER_PLAN};
use oi_core::storage::types::AppSnapshot;
use oi_ui::platform::Host;
use serde_json::{Value, json};
use steam_vent_proto_common::protobuf::Enum;
use steam_vent_proto_csgo::gcsdk_gcmessages::CMsgSOSingleObject;
use steam_vent_proto_csgo::gcsystemmsgs::ESOMsg;

const ACKNOWLEDGE: &str = "I've reviewed the dry run and want to move these items.";
const GONE: &str = "Some of those items are no longer in the source. Refresh and try again.";
const INVENTORY: &str = "inventory";

fn rule(id: &str, unit: u64, name: &str) -> Value {
    json!({
        "id": id,
        "targetUnitId": unit.to_string(),
        "conditions": [{ "kind": "name", "value": name }],
    })
}

/// The organiser of the account with these rules, as the user left them the last time.
fn organise(rules: &[Value], cx: &mut TestAppContext) -> Running {
    let mut app = start(holdings(), cx);
    let rules = Value::from(rules.to_vec()).to_string();
    let key = rules_storage_key(&RECORDED.steam_id);
    app.host.write_stored(&key, &rules);
    app.click("Storage");
    app.click("Organise\u{2026}");
    app
}

fn plans(app: &Running) -> Vec<Value> {
    let bodies = app.host.posted_to(TRANSFER_PLAN).into_iter();
    bodies
        .map(|body| serde_json::from_str(&body).unwrap())
        .collect()
}

/// What the Coordinator has to be asked for a plan, step by step and item by item. From one unit
/// to another an item leaves the first before it is added to the second.
fn asked_by(plan: &Value) -> Vec<String> {
    let mut asked = Vec::new();
    for step in plan["steps"].as_array().unwrap() {
        let (from, to) = (step["from"].as_str().unwrap(), step["to"].as_str().unwrap());
        for item in step["itemIds"].as_array().unwrap() {
            let item = item.as_str().unwrap();
            if from != INVENTORY {
                asked.push(format!("remove {item} from {from}"));
            }
            if to != INVENTORY {
                asked.push(format!("add {item} to {to}"));
            }
        }
    }
    asked
}

fn revision(state: &AppSnapshot) -> u64 {
    state.accounts[0].snapshot.revision
}

/// Steam says the item is gone, as it does when a trade takes it.
fn take_away(app: &Running, item: &Item) {
    let gc = app.world.wire().gc();
    gc.items(|items| items.retain(|held| held.id != item.id));
    let gone = CMsgSOSingleObject {
        type_id: Some(1),
        object_data: Some(encode(item, 0)),
        ..Default::default()
    };
    let destroy = ESOMsg::k_ESOMsg_Destroy.value().cast_unsigned();
    gc.gc_message(destroy, &gone);
}

#[gpui::test]
fn the_plan_the_user_confirmed_is_the_one_steam_is_asked_for(cx: &mut TestAppContext) {
    let rules = [rule("awp", PLAY, "AWP"), rule("mp", SPARE, "MP")];
    let mut app = organise(&rules, cx);
    app.click("Run plan\u{2026}");
    app.shows(&["This moves 3 items in 2 steps."]);
    // The dry run and the question cost nothing, and neither does the button without the tick.
    app.click("Move items");
    assert_eq!(plans(&app).len(), 0);
    assert_eq!(app.world.wire().spent(), [""; 0]);

    app.click(ACKNOWLEDGE);
    app.click("Move items");
    app.until(|state| has_finished(state) && is_synced(state));
    let plans = plans(&app);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0]["accountId"], RECORDED.steam_id.as_str());
    let asked = asked_by(&plans[0]);
    assert_eq!(app.world.wire().spent(), asked);
    let mut each = asked;
    each.sort();
    let mut wanted = [
        format!("add {AWP} to {PLAY}"),
        format!("remove {MP7} from {PLAY}"),
        format!("add {MP7} to {SPARE}"),
        format!("remove {MP9} from {PLAY}"),
        format!("add {MP9} to {SPARE}"),
    ];
    wanted.sort();
    assert_eq!(each, wanted);
    app.shows(&["Organiser moved 3 of 3 items in 2 steps", "Dismiss"]);
    let (said, _) = counts(&app);
    assert_eq!(
        said,
        [("Play skins".to_owned(), 1), ("Spare".to_owned(), 2)]
    );
    // The plan went as one request, and not as moves of its own beside it.
    assert_eq!(app.host.posted_to(TRANSFER), [""; 0]);
}

/// The dry run showed the rifle, and a trade took it before the user confirmed.
#[gpui::test]
fn an_item_that_left_after_the_dry_run_stops_the_plan_before_anything_moves(
    cx: &mut TestAppContext,
) {
    let mut app = organise(&[rule("awp", PLAY, "AWP")], cx);
    app.click("Run plan\u{2026}");
    app.shows(&["This moves 1 item in 1 step."]);
    app.click(ACKNOWLEDGE);
    let before = revision(&app.sync());
    take_away(
        &app,
        &Item {
            def_index: 9,
            ..loose(AWP)
        },
    );
    app.until(|state| revision(state) > before);

    app.click("Move items");
    let plans = plans(&app);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0]["steps"][0]["itemIds"], json!([AWP.to_string()]));
    app.shows(&[GONE]);
    assert_eq!(app.world.wire().spent(), [""; 0]);
    let state = app.sync();
    assert!(!has_finished(&state), "no transfer was started");
    let (said, _) = counts(&app);
    assert_eq!(said[0], ("Play skins".to_owned(), 2));
}

fn named(state: &AppSnapshot, name: &str) -> bool {
    let mut units = state.accounts[0].snapshot.units.iter();
    units.any(|unit| unit.name == name)
}

#[gpui::test]
fn a_new_name_for_a_unit_is_sent_once_and_is_there_after_a_restart(cx: &mut TestAppContext) {
    let mut app = start(holdings(), cx);
    app.click("Storage");
    app.click("Rename storage unit: Spare");
    app.shows(&["Storage unit name"]);
    app.press("cmd-a ctrl-a");
    app.type_text("  Boxes ");
    app.click("Save name");
    app.until(|state| named(state, "Boxes"));
    let sent = format!("name {SPARE} Boxes");
    assert_eq!(app.world.wire().spent(), [sent.as_str()]);
    let bodies = app.host.posted_to(RENAME_UNIT);
    let asked: Vec<Value> = bodies
        .iter()
        .map(|body| serde_json::from_str(body).unwrap())
        .collect();
    let body = json!({
        "accountId": RECORDED.steam_id,
        "id": SPARE.to_string(),
        "name": "Boxes",
    });
    assert_eq!(asked, [body]);
    app.shows(&["Boxes"]);
    app.hides(&["Spare", "Storage unit name"]);

    let mut app = app.restart(cx);
    app.until(|state| is_synced(state) && named(state, "Boxes"));
    app.click("Storage");
    app.shows(&["Boxes"]);
    app.hides(&["Spare"]);
    assert_eq!(app.world.wire().spent(), [sent.as_str()]);
}
