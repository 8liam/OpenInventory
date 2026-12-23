use gpui::{Pixels, px};
use std::time::Duration;

/// How long to wait after the last letter, so that typing sends one request.
pub const DEBOUNCE: Duration = Duration::from_millis(250);
pub const THUMB_SIDE: f32 = 32.0;
pub const ICON_SIZE: f32 = 14.0;
/// Where the window is wide enough for the field not to fill it.
pub const FIELD_WIDTH: Pixels = px(448.0);
/// Inside its border.
pub const LIST_HEIGHT: Pixels = px(318.0);
/// Above the notes and the list.
pub const NOTE_GAP: Pixels = px(8.0);
