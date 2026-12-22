use gpui::{Pixels, px};

pub const ICON_SIZE: f32 = 16.0;
pub const CHECK_SIZE: f32 = 14.0;
/// Wide enough for a long persona name, its label and its status.
pub const LIST_WIDTH: Pixels = px(272.0);
pub const MAX_LIST_HEIGHT: Pixels = px(280.0);
/// Between the button and the list.
pub const GAP: Pixels = px(6.0);
pub const WINDOW_MARGIN: Pixels = px(8.0);
/// The button, in the sidebar and in the header of a narrow window.
pub const SIDEBAR_SIDE: Pixels = px(32.0);
pub const HEADER_SIDE: Pixels = px(36.0);
pub const NOT_PORTED: &str = "Adding an account is not part of this preview yet";

pub mod keys {
    pub const NEXT: &str = "down";
    pub const PREVIOUS: &str = "up";
    pub const FIRST: &str = "home";
    pub const LAST: &str = "end";
    pub const CHOOSE: [&str; 2] = ["enter", "space"];
    pub const CLOSE: [&str; 2] = ["escape", "tab"];
}
