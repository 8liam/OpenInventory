use gpui::{Pixels, px};

pub const PADDING: f32 = 12.0;
pub const BORDER: f32 = 1.0;
/// From the edges of the picture to what lies on it.
pub const BADGE_INSET: Pixels = px(6.0);
pub const ATTACHMENT_SIDE: f32 = 20.0;
pub const TICK_PADDING: Pixels = px(4.0);
/// In a narrow window, where a finger may press it.
pub const NARROW_TICK_PADDING: Pixels = px(10.0);
pub const WEAPON_SIZE: Pixels = px(10.5);
pub const WEAPON_LINE: Pixels = px(11.0);
/// Two lines of attachments, and no more.
pub const ATTACHMENTS_HEIGHT: Pixels = px(44.0);
pub const WEAPON_TRACKING: f32 = 0.08;
pub const SELECT: &str = "Select item";
pub const LOCATION_SEPARATOR: &str = "·";
