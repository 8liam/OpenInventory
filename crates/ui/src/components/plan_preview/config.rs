use oi_core::organiser::types::{MovePlan, PlanProblem, PlanStep, RuleReport, UnitChange};
use oi_core::storage::config::storage_limits::UNIT_CAPACITY;

pub const HEADING: &str = "Dry run";
pub const NO_RULES: &str = "Add a rule to see what would move.";
pub const NOTHING_TO_MOVE: &str =
    "Nothing to move: every matching item is already where its rule wants it.";
pub const NO_MATCHES: &str =
    "Nothing to move: no items match your rules. Check each rule's filters.";
pub const INVENTORY_NOTE: &str = "Unit-to-unit moves pass through your inventory one item at a time, so keep at least one inventory slot free.";
pub const NO_CHANGES: &str = "Nothing is changed until you confirm.";
pub const STEPS: &str = "Moves";
pub const UNITS: &str = "Storage units after";
pub const RULES: &str = "Rules";
pub const PROBLEMS: &str = "Problems";
pub const BULLET: &str = "\u{2022}";

const fn one_or(count: usize, one: &'static str, other: &'static str) -> &'static str {
    if count == 1 { one } else { other }
}

/// "1 item" or "2 items".
pub fn items(count: usize) -> String {
    format!("{count} {}", one_or(count, "item", "items"))
}

pub fn steps(count: usize) -> String {
    format!("{count} {}", one_or(count, "step", "steps"))
}

pub fn summary(plan: &MovePlan) -> String {
    let actions = plan.gc_actions;
    format!(
        "{} would move in {} ({actions} Game Coordinator {}).",
        items(plan.items_to_move),
        steps(plan.steps.len()),
        one_or(actions, "action", "actions")
    )
}

pub fn step(step: &PlanStep) -> String {
    let via = if step.via_inventory {
        " (via inventory)"
    } else {
        ""
    };
    let count = items(step.item_ids.len());
    format!("{count}: {} → {}{via}", step.from_name, step.to_name)
}

pub fn unit(change: &UnitChange) -> String {
    let UnitChange {
        name,
        before,
        after,
        ..
    } = change;
    format!("{name}: {before} → {after} of {UNIT_CAPACITY}")
}

pub fn rule(number: usize, report: &RuleReport) -> String {
    if report.matched == 0 {
        return format!("Rule {number}: no items match");
    }
    let (moving, in_place) = (report.moving, report.already_in_place);
    let unplaced = if report.unplaced > 0 {
        format!(", {} can't be placed", report.unplaced)
    } else {
        String::new()
    };
    format!("Rule {number}: {moving} to move, {in_place} already in place{unplaced}")
}

/// `number` is a rule's place in the list, from its id.
pub fn problem(problem: &PlanProblem, number: impl Fn(&str) -> usize) -> String {
    match problem {
        PlanProblem::UnitNotLoaded { unit_name, .. } => format!(
            "{unit_name} hasn't finished loading, so its contents are unknown. Reload units and try again."
        ),
        PlanProblem::TargetMissing { rule_id } => format!(
            "Rule {} points at a storage unit that no longer exists. Remove or recreate it.",
            number(rule_id)
        ),
        PlanProblem::TargetFull {
            unit_name,
            unplaced,
            ..
        } => format!(
            "{unit_name} is full: {unplaced} matching {}.",
            one_or(
                *unplaced,
                "item stays where it is",
                "items stay where they are"
            )
        ),
        PlanProblem::SwapBlocked { unplaced } => format!(
            "{unplaced} {} full units to swap places, which can't be done. Free a slot first.",
            one_or(*unplaced, "item needs", "items need")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_problem_says_which_rule_or_unit_it_is_about() {
        let number = |id: &str| if id == "b" { 2 } else { 0 };
        let full = |unplaced| PlanProblem::TargetFull {
            unit_id: "u".to_owned(),
            unit_name: "Skins".to_owned(),
            unplaced,
        };
        assert_eq!(
            problem(&full(1), number),
            "Skins is full: 1 matching item stays where it is."
        );
        assert_eq!(
            problem(&full(2), number),
            "Skins is full: 2 matching items stay where they are."
        );
        let missing = PlanProblem::TargetMissing {
            rule_id: "b".to_owned(),
        };
        assert_eq!(
            problem(&missing, number),
            "Rule 2 points at a storage unit that no longer exists. Remove or recreate it."
        );
        let swap = PlanProblem::SwapBlocked { unplaced: 1 };
        assert_eq!(
            problem(&swap, number),
            "1 item needs full units to swap places, which can't be done. Free a slot first."
        );
    }

    #[test]
    fn a_rule_says_what_it_would_do() {
        let report = |matched, unplaced| RuleReport {
            rule_id: "a".to_owned(),
            matched,
            already_in_place: 1,
            moving: 2,
            unplaced,
        };
        assert_eq!(rule(1, &report(0, 0)), "Rule 1: no items match");
        assert_eq!(
            rule(1, &report(3, 0)),
            "Rule 1: 2 to move, 1 already in place"
        );
        assert_eq!(
            rule(3, &report(4, 1)),
            "Rule 3: 2 to move, 1 already in place, 1 can't be placed"
        );
    }
}
