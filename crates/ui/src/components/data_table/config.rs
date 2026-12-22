use crate::viewport::Viewport;
use gpui::{Pixels, Window, px};
use oi_core::utils::plural_types::PluralForms;

pub const ROW_HEIGHT: f32 = 40.0;
/// Rows and the header inset their cells by this much on each side.
pub const EDGE_PADDING: f32 = 16.0;
/// Between columns, so two right-aligned headers never run together.
pub const COLUMN_GAP: f32 = 12.0;
const SELECTION_WIDTH: f32 = 28.0;
/// On a narrow window, where the tick box needs room for a finger.
pub const WIDE_SELECTION_WIDTH: f32 = 44.0;
/// Room beside the rows for the scrollbar, there whether or not the rows need one, so that the
/// layout does not depend on how many there are.
pub const GUTTER: f32 = 15.0;
pub const HEADER_HEIGHT: Pixels = px(36.0);
/// On a narrow window with tick boxes.
pub const TALL_HEADER_HEIGHT: Pixels = px(44.0);
/// The line between the header and the rows.
pub const HEADER_LINE: Pixels = px(1.0);
pub const HEADER_SIZE: Pixels = px(11.0);
/// The table never gets smaller than this. On a short window the page scrolls instead.
pub const MIN_HEIGHT: Pixels = px(288.0);
pub const SORT_ICON_SIZE: f32 = 12.0;
pub const SORT_MENU_WIDTH: Pixels = px(192.0);

/// The background of a ticked row, as a part of the accent.
pub const CHECKED_SHARE: f32 = 0.12;
pub const CHECKED_HOVER_SHARE: f32 = 0.15;
/// The line down the left of a ticked row, which reads without colour.
pub const CHECKED_BAR: Pixels = px(2.0);

pub const EMPTY: &str = "No rows";
pub const ROWS: PluralForms = PluralForms {
    one: "row",
    other: "rows",
};
pub const SELECT_ALL: &str = "Select all rows";
pub const SELECT_ROW: &str = "Select row";
pub const ASCENDING: &str = "ascending";
pub const DESCENDING: &str = "descending";

/// How wide the column of tick boxes is.
pub fn selection_width(window: &Window) -> f32 {
    if Viewport::of(window).is_small_up() {
        SELECTION_WIDTH
    } else {
        WIDE_SELECTION_WIDTH
    }
}

pub mod keys {
    pub const NEXT: &str = "down";
    pub const PREVIOUS: &str = "up";
    pub const PAGE_DOWN: &str = "pagedown";
    pub const PAGE_UP: &str = "pageup";
    pub const FIRST: &str = "home";
    pub const LAST: &str = "end";
    pub const ACTIVATE: &[&str] = &["enter", "space"];
}
