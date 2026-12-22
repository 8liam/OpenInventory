use gpui::{Pixels, px};
use std::time::Duration;

/// The pointer waits this long, so passing over a row of icons shows nothing.
pub const DELAY: Duration = Duration::from_millis(300);
pub const MAX_WIDTH: Pixels = px(280.0);
pub const WINDOW_MARGIN: Pixels = px(8.0);
pub const GAP: Pixels = px(8.0);
/// With less room above the trigger the bubble opens below it.
pub const MIN_ROOM_ABOVE: Pixels = px(96.0);
/// "Sticker | Team | Event"
pub const NAME_SEPARATOR: &str = " | ";
pub const IMAGE_SIDE: f32 = 48.0;
pub const KIND_SIZE: Pixels = px(10.0);
pub const KIND_TRACKING: f32 = 0.08;
pub const TITLE_SIZE: Pixels = px(13.0);
pub const DETAIL_SIZE: Pixels = px(11.0);
/// Above the page, its lists and the lists of a dialog.
pub const PRIORITY: usize = 2;
pub const CLOSE_KEY: &str = "escape";
