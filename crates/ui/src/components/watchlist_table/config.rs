use crate::components::data_table::{Sort, SortOption, Track};
use gpui::{Pixels, px};
use oi_core::copy::watchlist::sort_options;
use oi_core::items::item_sort_config::SortDirection;

pub const ROW_HEIGHT: f32 = 56.0;
/// The change is under the name there.
pub const COMPACT_ROW_HEIGHT: f32 = 72.0;
pub const THUMB_SIDE: f32 = 40.0;
pub const ICON_SIZE: f32 = 14.0;
pub const REMOVE_SIDE: Pixels = px(28.0);
pub const REMOVING_OPACITY: f32 = 0.5;

pub mod ids {
    pub const ITEM: &str = "item";
    pub const PRICE: &str = "price";
    pub const CHANGE: &str = "change";
    pub const OWNED: &str = "owned";
    pub const REMOVE: &str = "remove";
}

/// When they do not all fit, Owned goes first and then the change.
pub mod tracks {
    use super::Track;

    pub const ITEM: Track = Track::share(4.0, 208.0);
    pub const COMPACT_ITEM: Track = Track::share(1.0, 0.0);
    pub const PRICE: Track = Track::share(1.0, 96.0);
    pub const COMPACT_PRICE: Track = Track::fixed(92.0);
    pub const CHANGE: Track = Track::share(1.4, 128.0).optional(2);
    pub const OWNED: Track = Track::share(0.6, 64.0).optional(1);
    pub const REMOVE: Track = Track::fixed(32.0);
}

pub const INITIAL_SORT: Sort = Sort {
    column: ids::PRICE,
    direction: SortDirection::Desc,
};

const fn option(
    id: &'static str,
    label: &'static str,
    column: &'static str,
    direction: SortDirection,
) -> SortOption {
    SortOption {
        id,
        label,
        trigger_label: label,
        sort: Sort { column, direction },
    }
}

pub const SORT_OPTIONS: [SortOption; 4] = [
    option(
        "price-desc",
        sort_options::PRICE_DESC,
        ids::PRICE,
        SortDirection::Desc,
    ),
    option(
        "price-asc",
        sort_options::PRICE_ASC,
        ids::PRICE,
        SortDirection::Asc,
    ),
    option(
        "change-desc",
        sort_options::CHANGE_DESC,
        ids::CHANGE,
        SortDirection::Desc,
    ),
    option(
        "change-asc",
        sort_options::CHANGE_ASC,
        ids::CHANGE,
        SortDirection::Asc,
    ),
];
