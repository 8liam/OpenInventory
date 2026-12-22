use crate::icons::{self, IconRef};

pub const COLUMN_COUNT: u32 = 4;
pub const EXPECTED_VALUE: &str = "EV";
pub const COST: &str = "Cost";
/// Separates the input ids that identify a contract.
pub const ID_SEPARATOR: &str = ":";

pub const EMPTY_ICON: IconRef = &icons::SEARCH_X;
pub const EMPTY_TITLE: &str = "No contracts found";
pub const EMPTY_BODY: &str = "No complete contract can be built from these skins. Try including storage unit items or another StatTrak filter.";

/// Placeholder cards while the search runs; real results vary up to the server's limit.
pub const SKELETON_CARDS: u32 = 3;
pub const SKELETON_OUTCOMES: u32 = 3;

pub const LOADING_CLASS: &str = "flex shrink-0 flex-col gap-3";
pub const SKELETON_CARD_CLASS: &str = "rounded-lg border p-3";
pub const SKELETON_TITLE_CLASS: &str = "mb-2 h-4 w-72 max-w-full";
pub const SKELETON_SUBTITLE_CLASS: &str = "mb-2 h-3 w-96 max-w-full";
pub const SKELETON_OUTCOMES_CLASS: &str = "grid gap-1 sm:grid-cols-2 lg:grid-cols-3";
pub const SKELETON_OUTCOME_CLASS: &str = "h-6";

pub const ROW_CLASS: &str = "h-10 cursor-pointer border-b hover:bg-muted";
pub const CELL_CLASS: &str = "px-2 sm:px-4 tabular";
pub const MONEY_CELL_CLASS: &str = "whitespace-nowrap px-2 sm:px-4 tabular";
pub const GAIN_CLASS: &str = "text-success";
pub const LOSS_CLASS: &str = "text-destructive";

/// "#1" for the best contract.
pub fn rank(index: usize) -> String {
    format!("#{}", index + 1)
}

/// The id of a contract's details, which its button opens.
pub fn details_id(index: usize) -> String {
    format!("contract-{index}")
}
