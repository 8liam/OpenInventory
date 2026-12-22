use crate::components::data_table::{SortDirection, SortOption, SortState, Track};
use oi_core::copy::watchlist::sort_options;

pub const WIDE_ROW_HEIGHT: f64 = 56.0;
pub const NARROW_ROW_HEIGHT: f64 = 72.0;
pub const THUMB_SIZE: u32 = 40;
pub const ICON_SIZE: u32 = 14;

pub const PRICE_COLUMN: &str = "price";
pub const CHANGE_COLUMN: &str = "change";

// Grid tracks. Owned hides first, then the change, when the table is narrow; compact rows keep
// the item (with its change under the name), the price and the remove button.
pub const ITEM_TRACK: Track = Track::new("4fr").min(208.0);
pub const ITEM_NARROW_TRACK: Track = Track::new("minmax(0, 1fr)");
pub const PRICE_TRACK: Track = Track::new("1fr").min(96.0);
pub const PRICE_NARROW_TRACK: Track = Track::new("92px");
pub const CHANGE_TRACK: Track = Track::new("1.4fr").min(128.0).optional(2);
pub const OWNED_TRACK: Track = Track::new("0.6fr").min(64.0).optional(1);
pub const REMOVE_TRACK: Track = Track::new("32px").min(32.0);

const fn sort(column_id: &'static str, direction: SortDirection) -> SortState {
    SortState {
        column_id,
        direction,
    }
}

const fn option(id: &'static str, label: &'static str, sort: SortState) -> SortOption {
    SortOption {
        id,
        label,
        trigger_label: None,
        sort,
    }
}

pub const INITIAL_SORT: SortState = sort(PRICE_COLUMN, SortDirection::Desc);
pub const SORT_OPTIONS: [SortOption; 4] = [
    option("price-desc", sort_options::PRICE_DESC, INITIAL_SORT),
    option(
        "price-asc",
        sort_options::PRICE_ASC,
        sort(PRICE_COLUMN, SortDirection::Asc),
    ),
    option(
        "change-desc",
        sort_options::CHANGE_DESC,
        sort(CHANGE_COLUMN, SortDirection::Desc),
    ),
    option(
        "change-asc",
        sort_options::CHANGE_ASC,
        sort(CHANGE_COLUMN, SortDirection::Asc),
    ),
];

pub const CHANGE_CLASS: &str = "inline-flex items-center gap-1 font-mono tabular-nums";
pub const UP_CLASS: &str = "text-success";
pub const DOWN_CLASS: &str = "text-destructive";
pub const RATIO_CLASS: &str = "font-sans text-muted-foreground";
pub const UNKNOWN_CLASS: &str = "cursor-help text-muted-foreground";
pub const OWNED_CLASS: &str = "tabular text-muted-foreground";
pub const REMOVE_BUTTON_CLASS: &str = "grid size-7 place-items-center rounded text-muted-foreground hover:bg-muted hover:text-foreground disabled:opacity-50";
pub const COMPACT_DETAIL_CLASS: &str = "mt-1 text-xs";
pub const ERROR_CLASS: &str = "mb-2 text-sm text-destructive";
