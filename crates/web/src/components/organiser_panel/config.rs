use oi_core::organiser::types::{ConditionKind, RuleCondition};

pub const TITLE: &str = "Organise storage units";
pub const DESCRIPTION: &str = "Rules decide where items belong. The first matching rule wins. Preview the plan, then confirm to run it.";
pub const RULES_HEADING: &str = "Rules";
pub const NO_RULES: &str = "No rules yet.";
pub const MISSING_UNIT: &str = "(missing unit)";
pub const MOVE_UP: &str = "Move rule up";
pub const MOVE_DOWN: &str = "Move rule down";
pub const REMOVE: &str = "Remove rule";
pub const ITEMS_UNAVAILABLE: &str =
    "Waiting for your items to load before a plan can be previewed.";
pub const STORED_LOCALLY: &str =
    "Rules are saved in this browser only, separately for each account.";
pub const ICON_SIZE: u32 = 14;
const CONDITION_JOIN: &str = " and ";

fn condition_text(condition: &RuleCondition) -> String {
    let value = &condition.value;
    match condition.kind {
        ConditionKind::Category => format!("type is {value}"),
        ConditionKind::Rarity => format!("rarity is {value}"),
        ConditionKind::Collection => format!("collection is {value}"),
        ConditionKind::Name => format!("name contains “{value}”"),
    }
}

/// A rule in words.
pub fn rule_text(conditions: &[RuleCondition], unit: &str) -> String {
    let conditions: Vec<String> = conditions.iter().map(condition_text).collect();
    format!("{} → {unit}", conditions.join(CONDITION_JOIN))
}

pub const RUN: &str = "Run plan…";
// Why Run is disabled, checked in this order; short, since the dry run above gives the detail.
pub const BUSY: &str = "A transfer is already running.";
pub const NEEDS_RULES: &str = "No rules to run yet.";
pub const RUN_BLOCKED: &str = "Fix the problems above to run the plan.";
pub const NO_MATCHES: &str = "No items match these rules, so there's nothing to run.";
pub const NOTHING_TO_MOVE: &str = "Already organised, so there's nothing to run.";

pub mod dialog {
    const TITLE: &str = "Run this plan?";
    pub const EFFECTS: [&str; 3] = [
        "Items are moved one at a time and each move is confirmed by Steam.",
        "Unit-to-unit moves pass through your inventory.",
        "You can cancel while it runs; items already moved stay moved.",
    ];
    pub const ACKNOWLEDGEMENT: &str = "I've reviewed the dry run and want to move these items.";
    pub const CONFIRM: &str = "Move items";
    pub const WORKING: &str = "Starting…";
    pub const CANCEL: &str = "Cancel";

    /// Names the account when there is more than one.
    pub fn title(account: Option<&str>) -> String {
        account.map_or_else(
            || TITLE.to_owned(),
            |account| format!("Run this plan on {account}?"),
        )
    }

    pub fn warning(items: usize, steps: usize) -> String {
        let item_word = if items == 1 { "item" } else { "items" };
        let step_word = if steps == 1 { "step" } else { "steps" };
        format!("This moves {items} {item_word} in {steps} {step_word}.")
    }
}

/// Scrolls on its own under the page header.
pub const ROOT_CLASS: &str = "flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto";
pub const MUTED_CLASS: &str = "text-muted-foreground";
pub const NOTE_CLASS: &str = "text-xs text-muted-foreground";
pub const HEADING_CLASS: &str = "font-medium";
pub const RULES_CLASS: &str = "flex flex-col gap-2";
pub const RULE_LIST_CLASS: &str = "flex flex-col gap-1";
pub const RULE_CLASS: &str =
    "flex items-center justify-between gap-2 rounded border px-3 py-1.5 text-sm";
pub const RULE_TEXT_CLASS: &str = "min-w-0 truncate";
pub const RULE_PREFIX_CLASS: &str = "tabular text-muted-foreground";
pub const RULE_ACTIONS_CLASS: &str = "flex shrink-0 gap-1";
pub const RUN_ROW_CLASS: &str = "flex flex-wrap items-center gap-3";
/// Stands in for `disabled:` styles: the button stays focusable and ignores presses.
pub const RUN_BLOCKED_CLASS: &str = "pointer-events-none opacity-50";
