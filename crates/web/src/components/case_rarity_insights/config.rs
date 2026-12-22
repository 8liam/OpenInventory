use oi_core::cases::types::CaseTier;

/// Tiers in the order they are listed, rarest last.
pub const DISPLAY_ORDER: [CaseTier; 5] = [
    CaseTier::MilSpec,
    CaseTier::Restricted,
    CaseTier::Classified,
    CaseTier::Covert,
    CaseTier::Gold,
];

pub const GRID_CLASS: &str = "grid grid-cols-1 gap-4 xl:grid-cols-5";
pub const STREAKS_PANEL_CLASS: &str = "xl:col-span-2 xl:self-start";
pub const STREAK_LIST_CLASS: &str =
    "grid grid-cols-2 gap-x-4 gap-y-4 sm:grid-cols-5 xl:grid-cols-1 xl:gap-y-0";
pub const STREAK_CLASS: &str = "min-w-0 xl:grid xl:grid-cols-[minmax(0,1fr)_auto] xl:items-baseline xl:gap-x-3 xl:border-b xl:py-3 xl:last:border-0";
pub const STREAK_TERM_CLASS: &str = "flex items-center gap-2 text-xs text-muted-foreground";
pub const STREAK_DOT_CLASS: &str = "h-2.5 w-2.5 shrink-0 rounded-full";
pub const STREAK_VALUE_CLASS: &str =
    "tabular mt-1 text-xl font-semibold leading-tight xl:col-start-2 xl:row-start-1 xl:mt-0";
pub const STREAK_NOTE_CLASS: &str = "text-xs text-muted-foreground xl:col-start-1 xl:row-start-2";
pub const EXPLAINER_CLASS: &str =
    "mt-4 border-t pt-3 text-xs leading-relaxed text-muted-foreground";
pub const EXPLAINER_SUMMARY_CLASS: &str = "cursor-pointer rounded-sm font-medium text-foreground outline-offset-2 focus-visible:outline-2 focus-visible:outline-accent-ink";
pub const EXPLAINER_BODY_CLASS: &str = "mt-2 space-y-2";
pub const ODDS_PANEL_CLASS: &str = "xl:col-span-3";
pub const EMPTY_CLASS: &str = "text-sm text-muted-foreground";
pub const UNCLASSIFIED_CLASS: &str = "mt-4 text-xs text-muted-foreground";

pub const UPPER_BOUND_SUMMARY: &str = "Why “Up to” and “Unknown rarity”?";
pub const UPPER_BOUND_BODY: [&str; 2] = [
    "Steam did not record the rarity of some openings in your history. If one of those came after your last confirmed pull of a tier, it might have been that tier.",
    "So we cannot say exactly how long ago you last pulled it. “Up to 42” means it was at most 42 cases ago, and may be fewer.",
];
