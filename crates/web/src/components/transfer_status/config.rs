pub const CANCEL: &str = "Cancel";
pub const CANCELLING: &str = "Stopping after this item…";
pub const CANCEL_FAILED: &str = "Could not cancel the move. Try again.";
pub const CANCELLED: &str = "Cancelled.";
pub const DISMISS: &str = "Dismiss";
pub const MAX_FAILURES_SHOWN: usize = 4;
pub const REGION_ID: &str = "transfer-status";
pub const REGION_LABEL: &str = "Transfer status";
pub const PROGRESS_LABEL: &str = "Transfer progress";
pub const ICON_SIZE: u32 = 14;
/// Roller dots under the belt, one per this many px.
pub const ROLLER_SPACING: u32 = 12;
pub const ROLLER_SIZE: u32 = 4;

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
    let unit = if steps == 1 { "step" } else { "steps" };
    format!("Organiser moved {done} of {total} items in {steps} {unit}")
}

pub fn more_failures(count: usize) -> String {
    format!("…and {count} more")
}

pub const REGION_CLASS: &str =
    "shrink-0 outline-offset-[-2px] focus-visible:outline-2 focus-visible:outline-accent-ink";
pub const BANNER_CLASS: &str = "mx-4 mb-4 flex flex-col gap-3 rounded-lg border border-border-strong bg-card px-4 py-3 md:mx-6 md:mb-6";
pub const OWNER_CLASS: &str = "text-xs text-muted-foreground";
pub const ROW_CLASS: &str = "flex flex-wrap items-center justify-between gap-2";
pub const TEXT_CLASS: &str = "tabular inline-flex flex-wrap items-center gap-x-2";
pub const DONE_CLASS: &str = "text-success";
pub const FAILED_CLASS: &str = "text-destructive";
pub const STATUS_ICON_CLASS: &str = "shrink-0";
/// The conveyor: two docks and a belt between them. Items ride it one at a time.
pub const CONVEYOR_CLASS: &str =
    "grid grid-cols-[minmax(0,6rem)_minmax(0,1fr)_minmax(0,6rem)] items-center gap-3";
pub const DOCK_CLASS: &str = "flex min-w-0 flex-col text-[11px] text-muted-foreground";
pub const DOCK_RIGHT_CLASS: &str = "text-right";
pub const DOCK_NAME_CLASS: &str = "truncate";
pub const DOCK_COUNT_CLASS: &str = "font-mono text-[13px] font-medium tabular-nums text-foreground";
pub const BELT_CLASS: &str = "relative h-7 overflow-hidden border-y border-control";
pub const ROLLERS_CLASS: &str = "absolute inset-x-0 bottom-0.5 h-1 w-full text-control";
pub const TILE_CLASS: &str =
    "belt-tile absolute top-1 h-3.5 w-10 rounded-sm border border-accent-ink bg-card";
pub const TRACK_CLASS: &str = "relative h-2 overflow-hidden rounded-sm border border-control";
/// Lime while live, grey once done.
pub const BAR_CLASS: &str =
    "absolute inset-y-0 left-0 border-r border-accent-edge bg-accent transition-[width]";
pub const BAR_DONE_CLASS: &str = "absolute inset-y-0 left-0 bg-fill-2";
pub const FAILURES_CLASS: &str = "flex flex-col gap-1 text-xs text-destructive";
