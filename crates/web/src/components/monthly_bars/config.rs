pub const HEIGHT: f64 = 120.0;
pub const MAX_MONTHS: usize = 24;
/// Up to this many months each bar carries its own count and month; beyond it only the ends are
/// labelled.
pub const LABELLED_MAX: usize = 12;
/// Up to this many bars the month under each is written in full; past it, just the month number
/// (the ends carry the year).
pub const FULL_MONTH_MAX: usize = 6;
/// Height kept free in a labelled column for its count above and month below the bar.
pub const LABEL_RESERVE: &str = "2.5rem";
/// Smallest drawn bar, so a month with a few openings is still visible next to a big one.
pub const MIN_BAR: &str = "2px";
pub const SUMMARY: &str = "View monthly counts";
/// Splits "2026-09" into its year and month number.
pub const MONTH_SEPARATOR: char = '-';

pub const CHART_CLASS: &str = "flex items-end gap-1";
/// Bars never grow past this width, so a couple of months don't become slabs.
pub const COLUMN_CLASS: &str = "flex h-full min-w-0 max-w-14 flex-1 flex-col justify-end gap-1";
pub const BAR_CLASS: &str =
    "w-full rounded-t bg-(--chart-1) opacity-85 transition-opacity hover:opacity-100";
pub const VALUE_CLASS: &str = "tabular text-center text-[11px] font-medium leading-none";
pub const MONTH_CLASS: &str = "tabular truncate text-center text-[11px] text-muted-foreground";
/// Many months: slim bars share the width and the chart's own height.
pub const SLIM_BAR_CLASS: &str =
    "min-w-0 flex-1 rounded-t bg-(--chart-1) opacity-85 transition-opacity hover:opacity-100";
pub const ENDS_CLASS: &str =
    "tabular mt-1.5 flex justify-between text-[11px] text-muted-foreground";
pub const DETAILS_CLASS: &str = "mt-3 text-xs";
pub const SUMMARY_CLASS: &str = "w-fit cursor-pointer rounded text-muted-foreground underline-offset-2 hover:text-foreground hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-ink";
pub const LIST_CLASS: &str = "mt-2 grid grid-cols-2 gap-x-5 gap-y-1 sm:grid-cols-3 lg:grid-cols-4";
pub const ITEM_CLASS: &str = "flex justify-between gap-2 border-b py-1";
pub const COUNT_CLASS: &str = "tabular font-medium";
