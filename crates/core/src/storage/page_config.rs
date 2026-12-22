//! Storage's units list sits beside the unit's contents only once the page is wide enough for
//! the 288px list and a table with every required column (56rem of content, about a 1170px
//! window with the sidebar). Narrower, the units scroll sideways above the contents, fading at
//! the cut-off edge with a "+N more" cue (see `UnitStrip`). The breakpoint is the page's own
//! width, a container query, so it follows the sidebar too.

pub const CONTAINER_CLASS: &str = "@container/storage flex min-h-0 flex-1 flex-col";
pub const SPLIT_CLASS: &str = "flex min-h-0 flex-1 flex-col gap-4 @min-[56rem]/storage:flex-row";
pub const UNITS_CLASS: &str = "flex shrink-0 gap-2 overflow-x-auto @min-[56rem]/storage:min-h-0 @min-[56rem]/storage:w-72 @min-[56rem]/storage:flex-col @min-[56rem]/storage:overflow-x-visible @min-[56rem]/storage:overflow-y-auto";
pub const CONTENTS_CLASS: &str = "flex min-h-0 min-w-0 flex-1 flex-col gap-3";
pub const ICON_SIZE: u32 = 12;

pub mod classes {
    pub const SPINNING: &str = "motion-safe:animate-spin";
    pub const ERROR_WRAP: &str = "contents";
    pub const MUTED: &str = "text-muted-foreground";
    pub const CONTENTS_HEADER: &str = "flex items-center justify-between gap-3";
    pub const UNIT_NAME: &str = "font-medium text-foreground";
    pub const VALUE_SKELETON: &str = "inline-block h-4 w-14 align-middle";
    pub const VALUE: &str = "tabular text-foreground";
    pub const SKELETON_REGION: &str = "flex min-h-0 flex-1 flex-col";
}
