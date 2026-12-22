//! Same layout as the dashboard's value hero: kicker, ledger figure, colophon of stats.

pub const ROOT_CLASS: &str = "@container border-b border-border-strong pb-5";
pub const TOP_CLASS: &str = "flex flex-col gap-5 @2xl:flex-row @2xl:items-end @2xl:justify-between";
pub const INTRO_CLASS: &str = "min-w-0";
pub const KICKER_CLASS: &str = "kicker";
pub const FIGURE_CLASS: &str = "figure mt-3 block text-[52px] leading-[0.9] @md:text-[72px]";
pub const STATS_CLASS: &str =
    "grid grid-cols-[auto_1fr] gap-x-4 gap-y-1.5 text-xs @2xl:w-64 @2xl:shrink-0";
pub const STAT_CLASS: &str = "contents";
pub const STAT_LABEL_CLASS: &str = "text-muted-foreground";
pub const STAT_VALUE_CLASS: &str = "font-mono tabular-nums text-foreground";
