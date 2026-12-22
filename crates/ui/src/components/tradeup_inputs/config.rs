use gpui::{Pixels, px};
use oi_core::copy::tradeup::{INPUTS, REMOVE};

/// Between the places for the inputs.
pub const SLOT_GAP: f32 = 6.0;
/// A place grows no wider than this, so five of them do not fill the panel.
pub const SLOT_MAX_WIDTH: f32 = 112.0;
/// How high a place is for its width.
pub const SLOT_RATIO: f32 = 4.0 / 3.0;
pub const NARROW_COLUMNS: usize = 5;
pub const SLOT_TEXT: Pixels = px(10.0);
pub const SLOT_LINE: Pixels = px(12.5);
pub const SLOT_NUMBER: Pixels = px(9.0);

/// The lines from the places to where they meet.
pub const FUNNEL_HEIGHT: Pixels = px(56.0);
/// How far from the middle the outermost lines end, as a part of the width.
pub const APEX_SHARE: f32 = 0.04;

pub const LIST_HEIGHT: Pixels = px(320.0);
/// A row without a second line of anything. More rows than this many fit no more.
pub const ROW_HEIGHT: Pixels = px(61.0);
pub const ROWS_THAT_FIT: usize = 5;
pub const ROW_PADDING: f32 = 8.0;
pub const INSPECT_WIDTH: f32 = 24.0;
pub const BOX_SIDE: f32 = 13.0;
pub const GAP: f32 = 12.0;
pub const NARROW_GAP: f32 = 8.0;
pub const FLOAT_WIDTH: f32 = 64.0;
pub const LOCATION_WIDTH: f32 = 112.0;
pub const PRICE_WIDTH: f32 = 80.0;
pub const DISABLED_OPACITY: f32 = 0.4;
/// A browser draws a box that cannot be ticked fainter still.
pub const DISABLED_BOX_OPACITY: f32 = 0.3;

/// "Inputs · 3/10".
pub fn panel_title(picked: usize, count: usize) -> String {
    format!("{INPUTS} · {picked}/{count}")
}

/// Says the rarity, which the slot only shows as a colour.
pub fn slot_label(name: &str, rarity: Option<&str>) -> String {
    match rarity.filter(|rarity| !rarity.is_empty()) {
        Some(rarity) => format!("{name} ({rarity}) · {REMOVE}"),
        None => format!("{name} · {REMOVE}"),
    }
}

/// Two digits, like a parts list.
pub fn slot_number(slot: usize) -> String {
    format!("{:02}", slot + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_names_the_rarity_when_it_knows_it() {
        assert_eq!(
            slot_label("M4A4 | Howl", Some("Covert")),
            "M4A4 | Howl (Covert) · Click to remove"
        );
        assert_eq!(
            slot_label("M4A4 | Howl", None),
            "M4A4 | Howl · Click to remove"
        );
        assert_eq!(slot_label("M4A4", Some("")), "M4A4 · Click to remove");
        assert_eq!((slot_number(0), slot_number(9)), ("01".into(), "10".into()));
    }
}
