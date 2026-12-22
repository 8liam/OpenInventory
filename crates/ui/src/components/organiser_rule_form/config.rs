use gpui::{Pixels, px};
use oi_core::organiser::types::ConditionKind;

pub const HEADING: &str = "New rule";
pub const CONDITION_KIND: &str = "Condition type";
pub const VALUE: &str = "Condition value";
pub const PLACEHOLDER: &str = "Value";
pub const ADD_CONDITION: &str = "Add condition";
pub const REMOVE_CONDITION: &str = "Remove condition";
pub const TARGET: &str = "Move matching items to";
pub const CHOOSE_TARGET: &str = "Choose a unit";
pub const ADD_RULE: &str = "Add rule";
pub const INVALID: &str = "Fill in every condition and choose a unit.";

pub const KIND_WIDTH: Pixels = px(176.0);
pub const TARGET_WIDTH: Pixels = px(224.0);
pub const VALUE_WIDTH: Pixels = px(384.0);
pub const VALUE_HEIGHT: Pixels = px(32.0);

pub const fn kind_label(kind: ConditionKind) -> &'static str {
    match kind {
        ConditionKind::Category => "Type is",
        ConditionKind::Rarity => "Rarity is",
        ConditionKind::Collection => "Collection is",
        ConditionKind::Name => "Name contains",
    }
}
