//! The rules that sort the storage units, and the plan they make.

use crate::harness::{Answers, DESKTOP, MAIN, Screen, Start};
use gpui::TestAppContext;
use oi_core::organiser::rules::rules_storage_key;
use oi_core::storage::config::storage_api::TRANSFER_PLAN;
use oi_core::storage::types::{AppSnapshot, TransferState};
use oi_ui::platform::Host;
use oi_ui::state::Route;
use serde_json::{Value, json};
use std::time::Duration;

const ACKNOWLEDGE: &str = "I've reviewed the dry run and want to move these items.";
const ELITE: &str = "1.";
const INVALID: &str = "Fill in every condition and choose a unit.";
/// The six Elite Builds of the inventory.
const BUILDS: [&str; 6] = [
    "41000000224",
    "41000000231",
    "41000000238",
    "41000000245",
    "41000000252",
    "41000000259",
];

fn rule(id: &str, unit: &str, conditions: &[(&str, &str)]) -> Value {
    let conditions = conditions
        .iter()
        .map(|(kind, value)| json!({ "kind": kind, "value": value }));
    json!({
        "id": id,
        "targetUnitId": unit,
        "conditions": conditions.collect::<Vec<_>>(),
    })
}

fn elite() -> Value {
    let conditions = [("rarity", "Mil-Spec Grade"), ("name", "Elite")];
    rule("elite", "40000000001", &conditions)
}

fn open(rules: &[Value], cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(&Start::default(), cx);
    let rules = Value::from(rules.to_vec()).to_string();
    screen.host.write_stored(&rules_storage_key(MAIN), &rules);
    screen.open_page(Route::Storage);
    screen.click("Organise…");
    screen
}

fn stored(screen: &Screen) -> Value {
    let stored = screen.host.read_stored(&rules_storage_key(MAIN)).unwrap();
    serde_json::from_str(&stored).unwrap()
}

fn plans(screen: &Screen) -> Vec<Value> {
    let bodies = screen.host.posted_to(TRANSFER_PLAN).into_iter();
    bodies
        .map(|body| serde_json::from_str(&body).unwrap())
        .collect()
}

fn tell(screen: &mut Screen, change: impl FnOnce(&mut AppSnapshot)) {
    let mut state = screen.host.state();
    state.accounts[0].snapshot.revision += 100;
    change(&mut state);
    screen.show(&state);
    screen.wait(Duration::from_secs(10));
}

#[gpui::test]
fn without_rules_nothing_runs(cx: &mut TestAppContext) {
    let mut screen = open(&[], cx);
    screen.shows(&[
        "No rules yet.",
        "Add a rule to see what would move.",
        "No rules to run yet.",
    ]);
    screen.click("Run plan…");
    screen.hides(&[ACKNOWLEDGE]);
    screen.click("Back to units");
    screen.shows(&["Play skins"]);
    screen.hides(&["No rules yet."]);
}

#[gpui::test]
fn a_plan_is_run_as_it_was_reviewed(cx: &mut TestAppContext) {
    let mut screen = open(&[elite()], cx);
    screen.shows(&[
        "rarity is Mil-Spec Grade and name contains “Elite” → Play skins",
        "6 items would move in 1 step (6 Game Coordinator actions).",
        "6 items: Inventory → Play skins",
        "Play skins: 13 → 19 of 1000",
        "Rule 1: 6 to move, 0 already in place",
    ]);
    screen.click("Run plan…");
    screen.shows(&[
        "Run this plan on Parity Main?",
        "This moves 6 items in 1 step.",
    ]);
    // Nothing happens without the tick.
    screen.click("Move items");
    assert!(plans(&screen).is_empty());
    screen.click(ACKNOWLEDGE);
    screen.host.answers.set(Answers::Held);
    screen.click("Move items");
    screen.click("Starting…");
    let plan = json!({
        "accountId": MAIN,
        "steps": [{ "from": "inventory", "to": "40000000001", "itemIds": BUILDS }],
    });
    assert_eq!(plans(&screen), std::slice::from_ref(&plan));
    screen.host.fail_held();
    screen.settle();
    screen.shows(&["The price list is unreadable"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Move items");
    assert_eq!(plans(&screen), [plan.clone(), plan]);
    screen.hides(&[ACKNOWLEDGE]);
    let state = screen.host.state();
    screen.show(&state);
    screen.shows(&[
        "Moving 0 of 6 from Inventory to Play skins \u{b7} Step 1 of 1",
        "A transfer is already running.",
    ]);
    screen.click("Run plan…");
    screen.hides(&[ACKNOWLEDGE]);
}

#[gpui::test]
fn every_step_of_a_plan_is_sent(cx: &mut TestAppContext) {
    let redlines = rule("redline", "40000000002", &[("name", "Redline")]);
    let mut screen = open(&[elite(), redlines], cx);
    screen.click("Run plan…");
    screen.shows(&["This moves 9 items in 3 steps."]);
    screen.click(ACKNOWLEDGE);
    screen.click("Move items");
    let plans = plans(&screen);
    assert_eq!(plans.len(), 1);
    let mut steps = plans[0]["steps"].as_array().unwrap().clone();
    // The planner's own tests cover the order of the steps, and of the items in one.
    for step in &mut steps {
        let ids = step["itemIds"].as_array_mut().unwrap();
        ids.sort_by_key(ToString::to_string);
    }
    steps.sort_by_key(|step| format!("{} {}", step["from"], step["to"]));
    let step = |from: &str, to: &str, ids: Value| json!({ "from": from, "to": to, "itemIds": ids });
    assert_eq!(
        steps,
        [
            step(
                "40000000001",
                "40000000002",
                json!(["41000000630", "41000000637"])
            ),
            step("inventory", "40000000001", json!(BUILDS)),
            step("inventory", "40000000002", json!(["41000000133"])),
        ]
    );
}

#[gpui::test]
fn news_behind_the_question_does_not_change_the_plan(cx: &mut TestAppContext) {
    let mut screen = open(&[elite()], cx);
    screen.click("Run plan…");
    screen.click(ACKNOWLEDGE);
    // The unit is nearly full now, so a plan made today would leave most of them out.
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.units[0].item_count = 998;
    });
    screen.shows(&["This moves 6 items in 1 step."]);
    screen.click("Move items");
    assert_eq!(plans(&screen)[0]["steps"][0]["itemIds"], json!(BUILDS));
}

#[gpui::test]
fn a_full_unit_gets_what_fits_and_a_missing_one_stops_the_plan(cx: &mut TestAppContext) {
    let mut screen = open(&[elite()], cx);
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.units[0].item_count = 998;
    });
    screen.shows(&[
        "Play skins is full: 4 matching items stay where they are.",
        "2 items would move in 1 step (2 Game Coordinator actions).",
        "Rule 1: 2 to move, 0 already in place, 4 can't be placed",
    ]);
    let gone = rule("gone", "49999999999", &[("name", "Agent")]);
    let mut screen = open(&[elite(), gone], cx);
    screen.shows(&[
        "name contains “Agent” → (missing unit)",
        "Rule 2 points at a storage unit that no longer exists. Remove or recreate it.",
        "Fix the problems above to run the plan.",
    ]);
    screen.click("Run plan…");
    screen.hides(&[ACKNOWLEDGE]);
}

#[gpui::test]
fn a_unit_whose_contents_are_unknown_stops_the_plan(cx: &mut TestAppContext) {
    let mut screen = open(&[elite()], cx);
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.units[0].loaded = false;
    });
    screen.shows(&[
        "Play skins hasn't finished loading, so its contents are unknown. Reload units and try again.",
        "Fix the problems above to run the plan.",
    ]);
}

#[gpui::test]
fn rules_that_move_nothing_say_why(cx: &mut TestAppContext) {
    let nothing = rule("none", "40000000001", &[("name", "no such item")]);
    let mut screen = open(&[nothing], cx);
    screen.shows(&[
        "Nothing to move: no items match your rules. Check each rule's filters.",
        "No items match these rules, so there's nothing to run.",
        "Rule 1: no items match",
    ]);
    let done = rule("done", "40000000001", &[("name", "Royal Blue")]);
    let mut screen = open(&[done], cx);
    screen.shows(&[
        "Nothing to move: every matching item is already where its rule wants it.",
        "Already organised, so there's nothing to run.",
    ]);
}

#[gpui::test]
fn the_order_of_the_rules_decides(cx: &mut TestAppContext) {
    let all = rule("all", "40000000004", &[("name", "Elite")]);
    let mut screen = open(&[elite(), all], cx);
    screen.shows(&["6 items: Inventory → Play skins", "Rule 2: no items match"]);
    // The last button drawn is that of the last rule, which cannot go further down.
    screen.click("Move rule down");
    assert_eq!(stored(&screen)[0]["id"], "elite");
    screen.click("Move rule up");
    assert_eq!(stored(&screen)[0]["id"], "all");
    screen.shows(&["6 items: Inventory → Empty unit"]);
    screen.click("Remove rule");
    let stored = stored(&screen);
    assert_eq!(stored.as_array().unwrap().len(), 1);
    assert_eq!(stored[0]["id"], "all");
    screen.shows(&[ELITE]);
}

#[gpui::test]
fn a_rule_is_made_with_the_form(cx: &mut TestAppContext) {
    let mut screen = open(&[], cx);
    screen.click("Add rule");
    screen.shows(&[INVALID]);
    screen.click("Condition value");
    screen.type_text("cont");
    // A type the user has, found by a part of it.
    screen.shows(&["Container"]);
    screen.press("down enter");
    screen.shows(&[INVALID]);
    screen.click("Choose a unit");
    screen.click("Cases & capsules");
    screen.hides(&[INVALID]);
    screen.click("Add condition");
    screen.click("Condition value");
    screen.type_text("  Clutch ");
    screen.click("Type is");
    screen.click("Name contains");
    screen.click("Condition value");
    // Enter adds it, and the list is not in the way.
    screen.press("enter");
    let stored = stored(&screen);
    let rule = &stored[0];
    assert_eq!(rule["targetUnitId"], "40000000002");
    let conditions = json!([
        { "kind": "category", "value": "Container" },
        { "kind": "name", "value": "Clutch" },
    ]);
    assert_eq!(rule["conditions"], conditions);
    assert_eq!(rule["id"].as_str().unwrap().len(), 32);
    screen.shows(&["1 item: Inventory → Cases & capsules", "Choose a unit"]);
    screen.hides(&["Remove condition", INVALID]);
}

#[gpui::test]
fn a_rule_has_four_conditions_at_most(cx: &mut TestAppContext) {
    let mut screen = open(&[], cx);
    for _ in 0..5 {
        screen.click("Add condition");
    }
    // Each line has the two controls, 40px below the last.
    let last = screen.at("Condition value").top();
    screen.click("Remove condition");
    let third = screen.at("Condition value").top();
    assert!(third < last);
    screen.click("Remove condition");
    screen.click("Remove condition");
    screen.hides(&["Remove condition"]);
    let first = screen.at("Condition value").top();
    assert_eq!((last - first) / (last - third), 3.0);
}

#[gpui::test]
fn rules_from_before_there_were_accounts_are_taken_over(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    let shared = oi_core::organiser::config::ORGANISER_STORAGE_KEY;
    screen
        .host
        .write_stored(shared, &json!([elite()]).to_string());
    screen.open_page(Route::Storage);
    screen.click("Organise…");
    screen.shows(&["6 items: Inventory → Play skins"]);
    assert_eq!(stored(&screen), json!([elite()]));
    assert_eq!(screen.host.read_stored(shared), None);
}

#[gpui::test]
fn a_plan_waits_for_the_items_and_for_the_move_before_it(cx: &mut TestAppContext) {
    let start = Start {
        window: DESKTOP,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    let rules = json!([elite()]).to_string();
    screen.host.write_stored(&rules_storage_key(MAIN), &rules);
    screen.host.answers.set(Answers::Never);
    screen.open_page(Route::Storage);
    screen.click("Organise…");
    let waiting = "Waiting for your items to load before a plan can be previewed.";
    screen.shows(&[waiting]);
    screen.hides(&["Dry run"]);
    screen.click("Run plan…");
    screen.hides(&[ACKNOWLEDGE]);

    let mut screen = open(&[elite()], cx);
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.transfer = TransferState::Running {
            total: 2,
            done: 1,
            from_name: "Inventory".to_owned(),
            to_name: "Play skins".to_owned(),
            plan: None,
        };
    });
    screen.shows(&["A transfer is already running."]);
    screen.click("Run plan…");
    screen.hides(&[ACKNOWLEDGE]);
}
