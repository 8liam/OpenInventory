use crate::components::data_table::{SortDirection, SortOption, SortState, Track};
use oi_core::items::item_sort_config::{self as sorts, ITEM_SORTS, ItemSort, ItemSortField};

/// Narrow rows are taller: the item name may wrap to two lines above the location / float line and
/// the highlight button. With the account's line of the all-accounts view they are taller still.
pub const WIDE_ROW_HEIGHT: f64 = 64.0;
pub const NARROW_ROW_HEIGHT: f64 = 104.0;
pub const NARROW_ROW_WITH_ACCOUNT_HEIGHT: f64 = 120.0;
/// Between the location and the float in a narrow row's detail line.
pub const DETAIL_SEPARATOR: &str = " · ";

pub const ITEM_ID: &str = ItemSortField::Item.as_str();
pub const FLOAT_ID: &str = ItemSortField::Float.as_str();
pub const HIGHLIGHTS_ID: &str = ItemSortField::Highlights.as_str();
pub const PRICE_ID: &str = ItemSortField::Price.as_str();
pub const ACCOUNT_ID: &str = "account";
pub const LOCATION_ID: &str = "location";
pub const TYPE_ID: &str = "type";
pub const INSPECT_ID: &str = "inspect";

/// Grid tracks, shared by the table and its loading skeleton. Minimums keep prices and floats
/// whole; when the table can't fit them all, Type hides first, then Location, then Account.
/// Compact rows keep the item, price and inspect action, with the other details under the name.
pub mod tracks {
    use super::Track;

    pub const ITEM: Track = Track::new("4fr").min(208.0);
    pub const ITEM_NARROW: Track = Track::new("minmax(0, 1fr)");
    pub const ACCOUNT: Track = Track::new("1.3fr").min(112.0).optional(3);
    pub const LOCATION: Track = Track::new("1.6fr").min(96.0).optional(2);
    pub const TYPE: Track = Track::new("1.2fr").min(80.0).optional(1);
    pub const FLOAT: Track = Track::new("0.9fr").min(64.0);
    pub const HIGHLIGHTS: Track = Track::new("0.7fr").min(76.0);
    pub const PRICE: Track = Track::new("0.9fr").min(96.0);
    pub const PRICE_NARROW: Track = Track::new("92px");
    pub const INSPECT: Track = Track::new("24px").min(24.0);
}

pub const INSPECT_CLASS: &str = "flex justify-end";
pub const MUTED_CLASS: &str = "text-muted-foreground";
pub const CHARMS_VALUE_CLASS: &str = "block text-xs font-normal text-muted-foreground";

const fn sort_state(sort: ItemSort) -> SortState {
    SortState {
        column_id: sort.field.as_str(),
        direction: match sort.direction {
            sorts::SortDirection::Asc => SortDirection::Asc,
            sorts::SortDirection::Desc => SortDirection::Desc,
        },
    }
}

const fn sort_option(sort: ItemSort) -> SortOption {
    SortOption {
        id: sort.id.as_str(),
        label: sort.label,
        trigger_label: Some(sort.trigger_label),
        sort: sort_state(sort),
    }
}

const fn sort_options() -> [SortOption; ITEM_SORTS.len()] {
    let mut options = [sort_option(ITEM_SORTS[0]); ITEM_SORTS.len()];
    let mut index = 1;
    while index < ITEM_SORTS.len() {
        options[index] = sort_option(ITEM_SORTS[index]);
        index += 1;
    }
    options
}

/// The compact table's sort menu, standing in for the Float and Highlights headers.
pub static SORT_OPTIONS: [SortOption; ITEM_SORTS.len()] = sort_options();
pub const INITIAL_SORT: SortState = SortState {
    column_id: PRICE_ID,
    direction: SortDirection::Desc,
};

/// Enough rows to fill a tall screen; the rest are clipped.
pub const SKELETON_ROWS: usize = 16;
