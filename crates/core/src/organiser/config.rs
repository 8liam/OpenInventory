/// Most rules one account keeps.
pub const MAX_RULES: usize = 50;
pub const MAX_CONDITIONS_PER_RULE: usize = 4;
/// Longest id or condition value, in Unicode code points.
pub const MAX_VALUE_LENGTH: usize = 100;
/// Steps in one plan request; a plan never legitimately needs more than every pair, chunked.
pub const MAX_PLAN_STEPS: usize = 500;

/// Rules are per account (unit ids only mean something within one):
/// `openinventory:organiser-rules:<steamId>`.
pub const ORGANISER_STORAGE_KEY: &str = "openinventory:organiser-rules";
pub const ORGANISER_STORAGE_SEPARATOR: &str = ":";

/// Game Coordinator actions one item takes. Unit to unit is two: out to the inventory, then into
/// the unit.
pub mod gc_actions_per_move {
    pub const DIRECT: usize = 1;
    pub const VIA_INVENTORY: usize = 2;
}
