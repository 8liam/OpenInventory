use gpui::{Pixels, px};

pub const CHOOSE_WIDTH: Pixels = px(240.0);

pub const REGION_LABEL: &str = "Move items";
pub const INVENTORY: &str = "Inventory";
pub const CLEAR: &str = "Clear";
pub const DESTINATION: &str = "Move to";
pub const CHOOSE: &str = "Choose destination";
pub const MOVE: &str = "Move";
pub const CONFIRM_BUTTON: &str = "Confirm move";
pub const BACK: &str = "Back";
pub const MIXED: &str = "Select items from one location at a time to move them.";
pub const VIA_INVENTORY: &str =
    "Unit-to-unit moves pass through your inventory, one item at a time.";
pub const BUSY: &str = "A transfer is running.";
pub const UNIT_FULL: &str = "full";
/// The destination before one is chosen.
pub const NO_DESTINATION: &str = "";

pub fn selected_label(count: usize) -> String {
    format!("{count} selected")
}

pub fn confirm(count: usize, from: &str, to: &str) -> String {
    let items = if count == 1 { "item" } else { "items" };
    format!("Move {count} {items} from {from} to {to}?")
}

pub fn too_many(max: usize) -> String {
    format!("You can move up to {max} items at once.")
}

pub fn unit_label(name: &str, item_count: u32, capacity: u32, full: bool) -> String {
    let full = if full {
        format!(" · {UNIT_FULL}")
    } else {
        String::new()
    };
    format!("{name} ({item_count}/{capacity}){full}")
}
