use oi_core::organiser::types::{PlanProblem, ProblemSeverity, RuleReport};

pub const HEADING: &str = "Dry run";
pub const NO_RULES: &str = "Add a rule to see what would move.";
pub const NOTHING_TO_MOVE: &str =
    "Nothing to move: every matching item is already where its rule wants it.";
pub const NO_MATCHES: &str =
    "Nothing to move: no items match your rules. Check each rule's filters.";
pub const INVENTORY_NOTE: &str = "Unit-to-unit moves pass through your inventory one item at a time, so keep at least one inventory slot free.";
pub const NO_CHANGES: &str = "Nothing is changed until you confirm.";
pub const STEPS_HEADING: &str = "Moves";
pub const VIA_INVENTORY: &str = " (via inventory)";
pub const UNITS_HEADING: &str = "Storage units after";
pub const RULES_HEADING: &str = "Rules";
pub const PROBLEMS_HEADING: &str = "Problems";

const fn choose(count: usize, one: &'static str, other: &'static str) -> &'static str {
    if count == 1 { one } else { other }
}

pub fn summary(items: usize, steps: usize, actions: usize) -> String {
    format!(
        "{items} {} would move in {steps} {} ({actions} Game Coordinator {}).",
        choose(items, "item", "items"),
        choose(steps, "step", "steps"),
        choose(actions, "action", "actions"),
    )
}

pub fn step(count: usize, from: &str, to: &str) -> String {
    format!("{count} {}: {from} → {to}", choose(count, "item", "items"))
}

pub fn unit_line(name: &str, before: i64, after: i64, capacity: u32) -> String {
    format!("{name}: {before} → {after} of {capacity}")
}

/// What the rule at `index`, counted from 1, does.
pub fn rule_line(index: usize, report: &RuleReport) -> String {
    let RuleReport {
        matched,
        moving,
        already_in_place,
        unplaced,
        ..
    } = report;
    if *matched == 0 {
        return format!("Rule {index}: no items match");
    }
    let stuck = if *unplaced > 0 {
        format!(", {unplaced} can't be placed")
    } else {
        String::new()
    };
    format!("Rule {index}: {moving} to move, {already_in_place} already in place{stuck}")
}

pub fn problem(problem: &PlanProblem, rule_index: impl Fn(&str) -> usize) -> String {
    match problem {
        PlanProblem::UnitNotLoaded { unit_name, .. } => format!(
            "{unit_name} hasn't finished loading, so its contents are unknown. Reload units and try again."
        ),
        PlanProblem::TargetMissing { rule_id } => format!(
            "Rule {} points at a storage unit that no longer exists. Remove or recreate it.",
            rule_index(rule_id)
        ),
        PlanProblem::TargetFull {
            unit_name,
            unplaced,
            ..
        } => format!(
            "{unit_name} is full: {unplaced} matching {} where {}.",
            choose(*unplaced, "item stays", "items stay"),
            choose(*unplaced, "it is", "they are"),
        ),
        PlanProblem::SwapBlocked { unplaced } => format!(
            "{unplaced} {} full units to swap places, which can't be done. Free a slot first.",
            choose(*unplaced, "item needs", "items need"),
        ),
    }
}

pub const fn severity_class(severity: ProblemSeverity) -> &'static str {
    match severity {
        ProblemSeverity::Error => "text-destructive",
        ProblemSeverity::Warning => "text-amber-600 dark:text-amber-400",
    }
}

pub const ROOT_CLASS: &str = "flex flex-col gap-3";
pub const HEADING_CLASS: &str = "font-medium";
pub const SUBHEADING_CLASS: &str = "text-sm font-medium";
pub const MUTED_CLASS: &str = "text-muted-foreground";
pub const NOTE_CLASS: &str = "text-xs text-muted-foreground";
pub const TABULAR_CLASS: &str = "tabular";
pub const PROBLEMS_CLASS: &str = "flex flex-col gap-1";
pub const PROBLEM_LIST_CLASS: &str = "list-disc space-y-1 pl-5 text-sm";
pub const STEP_LIST_CLASS: &str =
    "mt-1 list-decimal space-y-0.5 pl-5 text-sm text-muted-foreground";
pub const LINE_LIST_CLASS: &str = "mt-1 space-y-0.5 text-sm text-muted-foreground";
