use gpui::{Pixels, px};

pub const PICTURE_SIDE: f32 = 96.0;
pub const EARLIER_PICTURE_SIDE: f32 = 36.0;
/// The Game Coordinator gives what a Terminal charges in US cents.
pub const CHARGE_CURRENCY: &str = "USD";
pub const CENTS_PER_UNIT: f64 = 100.0;
pub const ARROW_SIZE: f32 = 11.0;
/// Between the parts of an item's detail line.
pub const SEPARATOR: &str = " · ";
pub const WEAPON_SIZE: Pixels = px(10.5);
pub const WEAPON_LINE: Pixels = px(16.0);
pub const WEAPON_TRACKING: f32 = 0.08;
pub const META_SIZE: Pixels = px(11.0);
/// Every line of the prices, so that names and amounts stay beside each other.
pub const FACT_LINE: Pixels = px(19.0);
