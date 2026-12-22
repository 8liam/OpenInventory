pub const ROOT_CLASS: &str =
    "flex min-h-0 flex-1 flex-col gap-4 overflow-hidden pb-4 [&>*]:shrink-0";
pub const BANNER_CLASS: &str =
    "flex flex-wrap items-center justify-between gap-3 rounded-xl border bg-card px-4 py-3";
pub const LIST_CLASS: &str = "flex flex-col gap-2.5";
pub const ROW_CLASS: &str = "flex items-center justify-between gap-3";
pub const ROW_ITEM_CLASS: &str = "flex min-w-0 items-center gap-3";
pub const ROW_SIDE_CLASS: &str = "flex shrink-0 flex-col items-end gap-0.5";
/// Rows in the streaks and odds panels, one per case tier.
pub const TIER_ROWS: usize = 5;
