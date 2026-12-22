/// Below this many points the history chart has nothing useful to show: two snapshots plus the
/// live value.
pub const MIN_HISTORY_POINTS: usize = 3;

pub const ROOT_CLASS: &str = "@container";
pub const TOP_CLASS: &str =
    "flex flex-col gap-6 pb-5 @3xl:flex-row @3xl:items-end @3xl:justify-between";
pub const INTRO_CLASS: &str = "min-w-0";
pub const KICKER_CLASS: &str = "kicker";
pub const FIGURE_CLASS: &str =
    "mt-4 text-[52px] @md:text-[72px] @3xl:text-[96px] @5xl:text-[120px]";
pub const CHANGE_CLASS: &str = "mt-4 min-h-5";
pub const STATS_CLASS: &str =
    "grid grid-cols-[auto_1fr] gap-x-4 gap-y-1.5 text-xs @3xl:w-72 @3xl:shrink-0";
pub const STAT_CLASS: &str = "contents";
pub const STAT_LABEL_CLASS: &str = "text-muted-foreground";
pub const STAT_VALUE_CLASS: &str = "min-w-0 font-mono tabular-nums text-foreground";
pub const STAT_DETAIL_CLASS: &str = "ml-2 font-sans text-muted-foreground";
pub const CHART_CLASS: &str = "border-y";
pub const EMPTY_CLASS: &str = "py-10 text-center text-muted-foreground";
