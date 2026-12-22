use gpui::{Pixels, px};

pub const REGION_LABEL: &str = "Transfer status";
pub const PROGRESS_LABEL: &str = "Transfer progress";
pub const CANCEL: &str = "Cancel";
pub const CANCELLING: &str = "Stopping after this item\u{2026}";
pub const CANCEL_FAILED: &str = "Could not cancel the move. Try again.";
pub const CANCELLED: &str = "Cancelled.";
pub const DISMISS: &str = "Dismiss";
pub const SEPARATOR: &str = " \u{b7} ";
/// The rest are counted.
pub const MOST_FAILURES: usize = 4;

pub const ICON_SIZE: f32 = 14.0;
pub const LIVE_DOT: Pixels = px(7.0);
pub const BLINK_MS: i64 = 1600;
pub const BLINK_OPACITY: f32 = 0.35;
pub const TRACK_HEIGHT: Pixels = px(8.0);

/// The place at each end of the belt.
pub const DOCK_WIDTH: Pixels = px(96.0);
pub const BELT_HEIGHT: Pixels = px(28.0);
pub const ROLLER_SPACING: f32 = 12.0;
pub const ROLLER_SIDE: f32 = 4.0;
pub const ROLLER_BOTTOM: Pixels = px(2.0);
pub const TILE_WIDTH: f32 = 40.0;
pub const TILE_HEIGHT: Pixels = px(14.0);
pub const TILE_TOP: Pixels = px(4.0);
pub const RIDE_MS: i64 = 1400;

pub fn running(done: u32, total: u32, from: &str, to: &str) -> String {
    format!("Moving {done} of {total} from {from} to {to}")
}

pub fn plan_step(step: u32, steps: u32) -> String {
    format!("Step {step} of {steps}")
}

pub fn finished(done: u32, total: u32, to: &str) -> String {
    format!("Moved {done} of {total} to {to}")
}

pub fn plan_finished(done: u32, total: u32, steps: u32) -> String {
    let noun = if steps == 1 { "step" } else { "steps" };
    format!("Organiser moved {done} of {total} items in {steps} {noun}")
}

pub fn more_failures(count: usize) -> String {
    format!("\u{2026}and {count} more")
}
