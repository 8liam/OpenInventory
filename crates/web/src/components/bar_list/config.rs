pub const DEFAULT_LIMIT: usize = 8;
pub const FALLBACK_COLOR: &str = "var(--muted-foreground)";
/// Read (not shown) between a row's label, count, value and share, so they never run together.
pub const SEPARATOR: &str = ", ";

pub const LIST_CLASS: &str = "flex flex-col border-t border-border-strong";
pub const ITEM_CLASS: &str =
    "group flex flex-col justify-center gap-1.5 border-b px-1 py-2 transition-opacity focus-inset";
/// Rows other than the highlighted one step back.
pub const ITEM_DIMMED_CLASS: &str = "opacity-60";
pub const ITEM_INTERACTIVE_CLASS: &str = "cursor-default hover:bg-muted";
pub const ROW_CLASS: &str = "flex items-baseline justify-between gap-3";
pub const LABEL_GROUP_CLASS: &str = "flex min-w-0 items-baseline gap-1.5";
/// The slice's colour as an 8px key: the same colour as its donut slice and its bar.
pub const TICK_CLASS: &str = "size-2 shrink-0 self-center rounded-[1px]";
pub const LABEL_CLASS: &str = "truncate";
pub const COUNT_CLASS: &str = "tabular shrink-0 text-xs text-muted-foreground";
pub const FIGURES_CLASS: &str = "shrink-0 font-mono text-xs tabular-nums";
pub const SHARE_CLASS: &str = "ml-2 inline-block w-11 text-right text-xs text-muted-foreground";
pub const SEPARATOR_CLASS: &str = "sr-only";
/// A hairline track; the bar sits on it in the slice's colour.
pub const TRACK_CLASS: &str = "relative flex h-1.5 items-center overflow-hidden before:absolute before:inset-x-0 before:h-px before:bg-border before:content-['']";
pub const BAR_CLASS: &str = "relative h-full rounded-[1px]";
