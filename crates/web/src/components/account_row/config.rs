pub const LABEL_SELECT_WIDTH: &str = "w-28";
pub const NO_LABEL_ID: &str = "none";
/// Every row lays out the same way for the panel's width: name and controls side by side when both
/// fit (a long name truncates), otherwise the controls drop under the name on every row.
pub const ROW_CLASS: &str = "@container flex flex-col gap-2 py-3 first:pt-0 last:pb-0";
pub const HEAD_CLASS: &str = "flex flex-col gap-2 @min-[28rem]:flex-row @min-[28rem]:items-center @min-[28rem]:justify-between @min-[28rem]:gap-3";
pub const IDENTITY_CLASS: &str = "flex min-w-0 items-center gap-2";
pub const STATUS_CLASS: &str = "shrink-0 text-xs text-muted-foreground";
pub const CONTROLS_CLASS: &str = "flex shrink-0 items-center gap-2";
pub const SAVING_CLASS: &str = "text-xs text-muted-foreground";
pub const PROBLEM_CLASS: &str = "flex flex-col gap-2 pl-3.5";
pub const PROBLEM_TEXT_CLASS: &str = "text-xs text-destructive";
pub const ERROR_CLASS: &str = "text-xs text-destructive";
