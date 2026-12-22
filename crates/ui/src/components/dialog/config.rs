use gpui::{Pixels, px};

/// How much of the page's light the backdrop takes.
pub const BACKDROP_OPACITY: f32 = 0.6;
/// Unless a dialog says otherwise.
pub const MAX_WIDTH_SHARE: f32 = 0.9;
/// Between a tall or wide dialog and the window's edge. A browser leaves as much at the sides.
pub const MARGIN: Pixels = px(16.0);

pub const DANGER_WIDTH: Pixels = px(448.0);
pub const ICON_SIZE: f32 = 20.0;
/// While something happens that cannot be stopped.
pub const WORKING_OPACITY: f32 = 0.5;
pub const BULLET: &str = "\u{2022}";
