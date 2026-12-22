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
/// The region that reports on a running transfer, in the app's frame.
pub const TRANSFER_STATUS_ID: &str = "transfer-status";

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

pub const ROOT_CLASS: &str = "flex shrink-0 flex-col gap-2 rounded-lg border bg-card px-4 py-3";
pub const LINE_CLASS: &str = "flex flex-wrap items-center gap-x-4 gap-y-2";
pub const COUNT_CLASS: &str = "font-medium";
pub const NOTE_CLASS: &str = "text-xs text-muted-foreground";
pub const CLEAR_CLASS: &str = "text-muted-foreground hover:text-foreground";
pub const PICKER_CLASS: &str =
    "flex w-full flex-col gap-2 sm:w-auto sm:flex-1 sm:flex-row sm:items-center sm:justify-end";
pub const DESTINATION_CLASS: &str = "flex items-center gap-2 text-muted-foreground sm:w-auto";
pub const DESTINATION_LABEL_CLASS: &str = "hidden sm:inline";
pub const SELECT_CLASS: &str = "w-full sm:w-60";
pub const MOVE_CLASS: &str = "w-full sm:w-auto";
pub const CONFIRM_CLASS: &str = "flex flex-col gap-2";
pub const CONFIRM_BUTTONS_CLASS: &str = "flex gap-2";
pub const ERROR_CLASS: &str = "text-destructive";
