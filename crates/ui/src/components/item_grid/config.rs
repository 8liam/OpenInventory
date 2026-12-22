use gpui::{Pixels, px};
use oi_core::utils::plural_types::PluralForms;

/// Cards share the row evenly, so this is the narrowest a card may get before a column is dropped.
pub const MIN_CARD_WIDTH: f32 = 160.0;
pub const GAP: f32 = 12.0;
pub const PADDING: f32 = 12.0;
/// Only a first guess for rows not yet on screen. Each row is measured and takes the height of its
/// tallest card.
pub const CARD_HEIGHT_WITH_LOCATION: f32 = 270.0;
pub const CARD_HEIGHT_WITHOUT_LOCATION: f32 = 250.0;
/// What is laid out above and below the part in view: about a row, so its pictures are ready.
pub const OVERDRAW: Pixels = px(270.0);
pub const MIN_HEIGHT: Pixels = px(368.0);
pub const HEADER_HEIGHT: Pixels = px(44.0);

pub const SELECT_ALL: &str = "Select all items";
pub const SELECT_ALL_TEXT: &str = "Select all";
pub const EMPTY: &str = "No items";
pub const COUNT: PluralForms = PluralForms {
    one: "item",
    other: "items",
};

pub mod keys {
    pub const LEFT: &str = "left";
    pub const RIGHT: &str = "right";
}
