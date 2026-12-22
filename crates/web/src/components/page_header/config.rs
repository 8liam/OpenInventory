pub fn account_chip(name: &str) -> String {
    format!("Account: {name}")
}

pub const ICON_SIZE: u32 = 12;
/// Where focus goes when the control that had it disappears (e.g. a banner that resolved).
pub const HEADING_ID: &str = "page-heading";
pub const HEADING_CLASS: &str = "rounded-sm text-lg font-semibold tracking-tight outline-offset-2";

pub const ROOT_CLASS: &str = "flex shrink-0 flex-wrap items-end justify-between gap-3";
pub const TITLE_BLOCK_CLASS: &str = "min-w-0";
pub const TITLE_ROW_CLASS: &str = "flex flex-wrap items-center gap-x-2.5 gap-y-1";
pub const CHIP_CLASS: &str = "inline-flex max-w-full items-center gap-1 truncate rounded-full border bg-card px-2 py-0.5 text-xs text-muted-foreground";
pub const CHIP_ICON_CLASS: &str = "shrink-0";
pub const CHIP_TEXT_CLASS: &str = "truncate";
pub const DESCRIPTION_CLASS: &str = "mt-0.5 text-xs text-muted-foreground";
pub const ACTIONS_CLASS: &str = "flex flex-wrap items-center gap-2 max-sm:w-full";
