use crate::components::plan_preview::{items, steps};
use oi_core::organiser::types::{ConditionKind, OrganiserRule};

pub const TITLE: &str = "Organise storage units";
pub const DESCRIPTION: &str = "Rules decide where items belong. The first matching rule wins. Preview the plan, then confirm to run it.";
pub const RULES: &str = "Rules";
pub const NO_RULES: &str = "No rules yet.";
pub const MISSING_UNIT: &str = "(missing unit)";
pub const MOVE_UP: &str = "Move rule up";
pub const MOVE_DOWN: &str = "Move rule down";
pub const REMOVE: &str = "Remove rule";
pub const ITEMS_UNAVAILABLE: &str =
    "Waiting for your items to load before a plan can be previewed.";
pub const STORED_LOCALLY: &str =
    "Rules are saved on this computer only, separately for each account.";
pub const RUN: &str = "Run plan…";

/// Why the plan cannot run. Short, since the dry run above has the details.
pub mod blocker {
    pub const BUSY: &str = "A transfer is already running.";
    pub const NEEDS_RULES: &str = "No rules to run yet.";
    pub const PROBLEMS: &str = "Fix the problems above to run the plan.";
    pub const NO_MATCHES: &str = "No items match these rules, so there's nothing to run.";
    pub const NOTHING_TO_MOVE: &str = "Already organised, so there's nothing to run.";
}

pub mod dialog {
    pub const TITLE: &str = "Run this plan?";
    pub const EFFECTS: [&str; 3] = [
        "Items are moved one at a time and each move is confirmed by Steam.",
        "Unit-to-unit moves pass through your inventory.",
        "You can cancel while it runs; items already moved stay moved.",
    ];
    pub const ACKNOWLEDGEMENT: &str = "I've reviewed the dry run and want to move these items.";
    pub const CONFIRM: &str = "Move items";
    pub const WORKING: &str = "Starting…";
    pub const CANCEL: &str = "Cancel";
}

pub const ICON_SIZE: f32 = 14.0;
pub const BLOCKED_OPACITY: f32 = 0.5;

const CONDITION_JOIN: &str = " and ";

pub fn number(index: usize) -> String {
    format!("{}.", index + 1)
}

pub fn title_for(account: &str) -> String {
    format!("Run this plan on {account}?")
}

pub fn warning(item_count: usize, step_count: usize) -> String {
    format!("This moves {} in {}.", items(item_count), steps(step_count))
}

/// "type is Container and name contains “case” → Cases"
pub fn rule_text(rule: &OrganiserRule, unit: &str) -> String {
    let conditions = rule.conditions.iter().map(|condition| {
        let value = &condition.value;
        match condition.kind {
            ConditionKind::Category => format!("type is {value}"),
            ConditionKind::Rarity => format!("rarity is {value}"),
            ConditionKind::Collection => format!("collection is {value}"),
            ConditionKind::Name => format!("name contains “{value}”"),
        }
    });
    let conditions: Vec<_> = conditions.collect();
    format!("{} → {unit}", conditions.join(CONDITION_JOIN))
}
