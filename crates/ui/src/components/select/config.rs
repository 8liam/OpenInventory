use gpui::{Pixels, px};

/// Lists longer than this get a search field.
pub const SEARCH_THRESHOLD: usize = 7;
pub const SEARCH: &str = "Search";
pub const NO_MATCHES: &str = "No matches";
pub const ICON_SIZE: f32 = 14.0;
pub const TRIGGER_ICON_SIZE: f32 = 16.0;
/// The trigger, and its touch-sized version in a narrow window.
pub const HEIGHT: Pixels = px(32.0);
pub const NARROW_HEIGHT: Pixels = px(36.0);
/// Between the trigger and the list.
pub const GAP: Pixels = px(6.0);
pub const WINDOW_MARGIN: Pixels = px(8.0);
pub const MAX_LIST_HEIGHT: Pixels = px(280.0);
/// The search field above the options, which comes on top of [`MAX_LIST_HEIGHT`].
pub const SEARCH_HEIGHT: Pixels = px(36.0);
/// The line around the list, above and below.
pub const LIST_BORDERS: Pixels = px(2.0);
/// The list is as wide as the trigger, and at least this wide.
pub const MIN_LIST_WIDTH: Pixels = px(176.0);
pub const DETAIL_SIZE: Pixels = px(11.0);
/// Lists lie above the page. A dialog is above the page too, and its lists above it.
pub const LIST_PRIORITY: usize = 1;
