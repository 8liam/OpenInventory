//! The tests of `organiser.plan.test.ts`; its schema tests are in `validate.rs`.

use serde_json::json;

use super::config::MAX_PLAN_STEPS;
use super::matching::matches_rule;
use super::plan::compute_plan;
use super::types::*;
use super::validate::parse_plan_request;
use crate::items::types::{INVENTORY_LOCATION_ID as INVENTORY, ItemView};
use crate::storage::config::storage_limits::{MAX_ITEMS_PER_TRANSFER, UNIT_CAPACITY as CAP};
use crate::storage::types::StorageUnit;

fn item(id: &str, location: &str) -> ItemView {
    ItemView {
        id: id.to_owned(),
        name: format!("Item {id}"),
        market_hash_name: None,
        category: "Container".to_owned(),
        location_id: location.to_owned(),
        ..crate::items::test_items::item()
    }
}

fn named(id: &str, location: &str, name: &str) -> ItemView {
    ItemView {
        name: name.to_owned(),
        ..item(id, location)
    }
}

fn many(prefix: &str, location: &str, count: usize, name: &str) -> Vec<ItemView> {
    (0..count)
        .map(|at| named(&format!("{prefix}{at}"), location, name))
        .collect()
}

fn unit(id: &str, item_count: u32) -> StorageUnit {
    StorageUnit {
        id: id.to_owned(),
        name: format!("Unit {id}"),
        item_count,
        loaded: true,
    }
}

fn condition(kind: ConditionKind, value: &str) -> RuleCondition {
    RuleCondition {
        kind,
        value: value.to_owned(),
    }
}

fn category(value: &str) -> RuleCondition {
    condition(ConditionKind::Category, value)
}

fn name_has(value: &str) -> RuleCondition {
    condition(ConditionKind::Name, value)
}

fn rule<const N: usize>(id: &str, target: &str, conditions: [RuleCondition; N]) -> OrganiserRule {
    OrganiserRule {
        id: id.to_owned(),
        target_unit_id: target.to_owned(),
        conditions: conditions.into(),
    }
}

fn containers_to(id: &str, target: &str) -> OrganiserRule {
    rule(id, target, [category("Container")])
}

fn plan(items: &[ItemView], units: &[StorageUnit], rules: &[OrganiserRule]) -> MovePlan {
    let items: Vec<PlannerItem<'_>> = items.iter().map(PlannerItem::from).collect();
    compute_plan(&PlanInput {
        items: &items,
        units,
        rules,
    })
}

fn full(unit_id: &str, unplaced: usize) -> PlanProblem {
    PlanProblem::TargetFull {
        unit_id: unit_id.to_owned(),
        unit_name: format!("Unit {unit_id}"),
        unplaced,
    }
}

fn step_position(plan: &MovePlan, matches: impl Fn(&PlanStep) -> bool) -> usize {
    plan.steps.iter().position(matches).unwrap()
}

#[test]
fn category_rarity_and_collection_ignore_case_and_names_match_by_substring() {
    let skin = ItemView {
        category: "Rifle".to_owned(),
        rarity_name: Some("Classified".to_owned()),
        collections: vec!["The Phoenix Collection".to_owned()],
        ..named("1", INVENTORY, "AK-47 | Redline")
    };
    let matches = |condition| matches_rule(&PlannerItem::from(&skin), &rule("r", "u", [condition]));
    assert!(matches(category("rifle")));
    assert!(matches(condition(ConditionKind::Rarity, "classified")));
    assert!(matches(condition(
        ConditionKind::Collection,
        "the phoenix collection"
    )));
    assert!(matches(name_has("redline")));
    assert!(!matches(category("rif")));
    assert!(!matches(name_has("case")));
}

#[test]
fn every_condition_must_match() {
    let hardened = ItemView {
        category: "Rifle".to_owned(),
        ..named("1", INVENTORY, "Case Hardened")
    };
    let crate_item = named("2", INVENTORY, "Chroma Case");
    let both = rule("r", "u", [category("Container"), name_has("case")]);
    assert!(!matches_rule(&PlannerItem::from(&hardened), &both));
    assert!(matches_rule(&PlannerItem::from(&crate_item), &both));
}

#[test]
fn an_item_without_a_rarity_matches_no_rarity() {
    let rarity = rule("r", "u", [condition(ConditionKind::Rarity, "x")]);
    assert!(!matches_rule(
        &PlannerItem::from(&item("1", INVENTORY)),
        &rarity
    ));
}

#[test]
fn moves_matching_inventory_items_into_the_target_unit() {
    let other = ItemView {
        category: "x".to_owned(),
        ..item("2", INVENTORY)
    };
    let plan = plan(
        &[item("1", INVENTORY), other],
        &[unit("u2", 0)],
        &[containers_to("r", "u2")],
    );
    assert_eq!(
        plan.steps,
        [PlanStep {
            from: "inventory".to_owned(),
            to: "u2".to_owned(),
            from_name: "Inventory".to_owned(),
            to_name: "Unit u2".to_owned(),
            item_ids: vec!["1".to_owned()],
            via_inventory: false,
        }]
    );
    assert_eq!((plan.items_to_move, plan.gc_actions), (1, 1));
    assert!(plan.executable);
    assert_eq!(
        plan.unit_changes,
        [UnitChange {
            unit_id: "u2".to_owned(),
            name: "Unit u2".to_owned(),
            before: 0,
            after: 1,
            incoming: 1,
            outgoing: 0,
        }]
    );
}

#[test]
fn unit_to_unit_moves_go_via_the_inventory_and_count_both_gc_actions() {
    let plan = plan(
        &[item("1", "u1"), item("2", "u1")],
        &[unit("u1", 2), unit("u2", 0)],
        &[containers_to("r", "u2")],
    );
    assert!(plan.steps[0].via_inventory);
    assert_eq!(plan.gc_actions, 4);
    let changes: Vec<_> = plan
        .unit_changes
        .iter()
        .map(|change| (change.unit_id.as_str(), change.before, change.after))
        .collect();
    assert_eq!(changes, [("u1", 2, 0), ("u2", 0, 2)]);
}

#[test]
fn the_first_matching_rule_wins_even_when_a_later_rule_also_matches() {
    let plan = plan(
        &[item("1", INVENTORY)],
        &[unit("a", 0), unit("b", 0)],
        &[
            containers_to("first", "a"),
            rule("second", "b", [name_has("item")]),
        ],
    );
    assert_eq!(plan.steps[0].to, "a");
    let reports: Vec<_> = plan
        .rule_reports
        .iter()
        .map(|report| (report.rule_id.as_str(), report.matched, report.moving))
        .collect();
    assert_eq!(reports, [("first", 1, 1), ("second", 0, 0)]);
}

#[test]
fn items_already_in_place_stay_out_of_the_plan_and_later_rules_reach() {
    let plan = plan(
        &[item("1", "a")],
        &[unit("a", 1), unit("b", 0)],
        &[containers_to("first", "a"), containers_to("second", "b")],
    );
    assert!(plan.steps.is_empty() && plan.items_to_move == 0 && !plan.executable);
    assert_eq!(
        plan.rule_reports[0],
        RuleReport {
            rule_id: "first".to_owned(),
            matched: 1,
            already_in_place: 1,
            moving: 0,
            unplaced: 0,
        }
    );
}

#[test]
fn a_rule_whose_target_is_gone_is_skipped_and_blocks_the_plan() {
    let plan = plan(
        &[item("1", INVENTORY)],
        &[unit("a", 0)],
        &[containers_to("lost", "gone"), containers_to("kept", "a")],
    );
    let rule_id = "lost".to_owned();
    assert_eq!(plan.problems, [PlanProblem::TargetMissing { rule_id }]);
    assert_eq!(plan.steps[0].to, "a");
    assert!(plan.blocked && !plan.executable);
}

#[test]
fn the_plan_is_blocked_while_any_unit_is_still_loading() {
    let loading = StorageUnit {
        loaded: false,
        ..unit("b", 5)
    };
    let plan = plan(
        &[item("1", INVENTORY)],
        &[unit("a", 0), loading],
        &[containers_to("r", "a")],
    );
    assert_eq!(
        plan.problems,
        [PlanProblem::UnitNotLoaded {
            unit_id: "b".to_owned(),
            unit_name: "Unit b".to_owned(),
        }]
    );
    assert!(!plan.executable);
}

#[test]
fn only_what_fits_in_a_nearly_full_unit_is_placed() {
    let plan = plan(
        &many("c", INVENTORY, 10, "x"),
        &[unit("a", CAP - 4)],
        &[containers_to("r", "a")],
    );
    assert_eq!(plan.items_to_move, 4);
    assert_eq!(plan.steps[0].item_ids, ["c0", "c1", "c2", "c3"]);
    assert_eq!(plan.problems, [full("a", 6)]);
    assert_eq!(plan.rule_reports[0].unplaced, 6);
    assert_eq!(plan.unit_changes[0].after, i64::from(CAP));
    assert!(
        plan.executable,
        "a warning still lets the placeable part run"
    );
}

#[test]
fn scarce_room_goes_to_the_earlier_rule() {
    let plan = plan(
        &[
            named("late", INVENTORY, "zzz"),
            named("early", INVENTORY, "aaa"),
        ],
        &[unit("a", CAP - 1)],
        &[
            rule("one", "a", [name_has("aaa")]),
            rule("two", "a", [name_has("zzz")]),
        ],
    );
    assert_eq!(plan.steps[0].item_ids, ["early"]);
}

#[test]
fn room_freed_by_items_leaving_a_full_unit_counts() {
    let mut items = many("out", "a", 3, "leaver");
    items.extend(many("in", INVENTORY, 3, "arrival"));
    let plan = plan(
        &items,
        &[unit("a", CAP), unit("b", 0)],
        &[
            rule("leave", "b", [name_has("leaver")]),
            rule("arrive", "a", [name_has("arrival")]),
        ],
    );
    assert_eq!(plan.items_to_move, 6);
    assert_eq!(plan.problems, []);
    let emptied = step_position(&plan, |step| step.from == "a");
    let filled = step_position(&plan, |step| step.from == INVENTORY);
    assert!(
        emptied < filled,
        "the unit empties before the inventory fills it"
    );
    let change = plan
        .unit_changes
        .iter()
        .find(|change| change.unit_id == "a");
    assert_eq!(change.unwrap().after, i64::from(CAP));
}

#[test]
fn a_rejected_leaver_keeps_taking_room_in_its_own_unit() {
    // b's leavers go to c, which has no room, so they stay, so b stays full, so a's items stay too.
    let mut items = many("x", "a", 2, "to-b");
    items.extend(many("y", "b", 2, "to-c"));
    let plan = plan(
        &items,
        &[unit("a", 2), unit("b", CAP), unit("c", CAP)],
        &[
            rule("one", "b", [name_has("to-b")]),
            rule("two", "c", [name_has("to-c")]),
        ],
    );
    assert_eq!(plan.items_to_move, 0);
    assert_eq!(plan.problems.len(), 2);
    assert!(plan.problems.contains(&full("b", 2)) && plan.problems.contains(&full("c", 2)));
}

fn swap(a: u32, b: u32) -> MovePlan {
    plan(
        &[named("x", "a", "to-b"), named("y", "b", "to-a")],
        &[unit("a", a), unit("b", b)],
        &[
            rule("one", "b", [name_has("to-b")]),
            rule("two", "a", [name_has("to-a")]),
        ],
    )
}

#[test]
fn a_swap_between_two_full_units_is_blocked_rather_than_looping() {
    let plan = swap(CAP, CAP);
    assert!(plan.steps.is_empty());
    assert_eq!(plan.problems, [PlanProblem::SwapBlocked { unplaced: 2 }]);
    assert_eq!(plan.rule_reports[0].unplaced, 1);
}

#[test]
fn a_swap_completes_when_one_unit_has_a_free_slot_to_start_it() {
    let plan = swap(CAP, CAP - 1);
    assert_eq!(plan.items_to_move, 2);
    assert_eq!(plan.problems, []);
}

#[test]
fn a_move_never_exceeds_the_transfer_limit_or_the_units_capacity() {
    let plan = plan(
        &many("c", INVENTORY, MAX_ITEMS_PER_TRANSFER + 5, "x"),
        &[unit("a", 0), unit("b", 0)],
        &[containers_to("r", "a")],
    );
    assert_eq!(plan.items_to_move, 1000);
    assert!(
        plan.steps
            .iter()
            .all(|step| step.item_ids.len() <= MAX_ITEMS_PER_TRANSFER)
    );
    assert_eq!(plan.problems[0].kind(), ProblemKind::TargetFull);
}

#[test]
fn a_unit_drains_before_another_pushes_into_it() {
    let mut items = many("m", "a", 3, "to-b");
    items.extend(many("n", "b", 2, "to-c"));
    let plan = plan(
        &items,
        &[unit("a", 3), unit("b", CAP - 1), unit("c", 0)],
        &[
            rule("one", "b", [name_has("to-b")]),
            rule("two", "c", [name_has("to-c")]),
        ],
    );
    assert_eq!(plan.items_to_move, 5);
    assert_eq!(plan.problems, []);
    let into_b = plan
        .steps
        .iter()
        .filter(|step| step.from == "a" && step.to == "b");
    assert_eq!(into_b.count(), 1);
    let first_out = step_position(&plan, |step| step.from == "b");
    let first_in = step_position(&plan, |step| step.to == "b");
    assert!(first_out < first_in);
}

#[test]
fn a_plan_never_has_more_steps_than_a_plan_request_may_carry() {
    // One free slot each way forces tiny steps; the rest is reported, not sent.
    let mut items = many("x", "a", 300, "to-b");
    items.extend(many("y", "b", 300, "to-a"));
    let plan = plan(
        &items,
        &[unit("a", CAP), unit("b", CAP - 1)],
        &[
            rule("one", "b", [name_has("to-b")]),
            rule("two", "a", [name_has("to-a")]),
        ],
    );
    assert_eq!(plan.steps.len(), MAX_PLAN_STEPS);
    let steps: Vec<_> = plan
        .steps
        .iter()
        .map(|step| json!({ "from": step.from, "to": step.to, "itemIds": step.item_ids }))
        .collect();
    assert!(parse_plan_request(json!({ "steps": steps })).is_ok());
    let mut problems = plan.problems.iter();
    assert!(problems.any(|problem| problem.kind() == ProblemKind::SwapBlocked));
    assert!(plan.executable);
}

#[test]
fn no_rules_means_an_empty_plan_that_is_not_blocked() {
    let plan = plan(&[item("1", INVENTORY)], &[unit("a", 0)], &[]);
    assert!(plan.steps.is_empty() && !plan.executable && !plan.blocked);
}
