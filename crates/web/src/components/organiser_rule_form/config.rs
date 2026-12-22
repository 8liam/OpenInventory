use oi_core::organiser::types::ConditionKind;

pub const HEADING: &str = "New rule";
pub const CONDITION_KIND_LABEL: &str = "Condition type";
pub const VALUE_LABEL: &str = "Condition value";
pub const VALUE_PLACEHOLDER: &str = "Value";
pub const ADD_CONDITION: &str = "Add condition";
pub const REMOVE_CONDITION: &str = "Remove condition";
pub const TARGET_LABEL: &str = "Move matching items to";
pub const CHOOSE_TARGET: &str = "Choose a unit";
/// The unit before one is chosen.
pub const NO_TARGET: &str = "";
pub const ADD_RULE: &str = "Add rule";
pub const INVALID: &str = "Fill in every condition and choose a unit.";

pub const fn kind_label(kind: ConditionKind) -> &'static str {
    match kind {
        ConditionKind::Category => "Type is",
        ConditionKind::Rarity => "Rarity is",
        ConditionKind::Collection => "Collection is",
        ConditionKind::Name => "Name contains",
    }
}

/// The id of the list of suggestions for a kind of condition.
pub fn list_id(kind: ConditionKind) -> String {
    format!("organiser-suggestions-{kind}")
}

pub const FORM_CLASS: &str = "flex flex-col gap-2";
pub const HEADING_CLASS: &str = "font-medium";
pub const ROW_CLASS: &str = "flex flex-wrap items-center gap-2";
pub const KIND_CLASS: &str = "w-44";
pub const INPUT_CLASS: &str = "h-8 min-w-0 max-w-sm flex-1 rounded border bg-background px-2 text-sm focus-visible:border-accent-ink";
pub const TARGET_LABEL_CLASS: &str = "text-muted-foreground";
pub const TARGET_CLASS: &str = "w-56";
pub const BUTTONS_CLASS: &str = "flex flex-wrap gap-2";
pub const ERROR_CLASS: &str = "text-sm text-destructive";
