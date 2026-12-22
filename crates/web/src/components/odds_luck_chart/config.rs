use oi_core::cases::odds_luck_types::LuckStatus;

pub const EXPECTED_DECIMALS: usize = 1;
pub const DOT_SIZE_PX: f64 = 14.0;

/// Where an axis word sits; the end labels hug the plot edges so they are not clipped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placement {
    Start,
    Percent(f64),
    End,
}

/// Axis words, left to right.
pub const AXIS_LABELS: [(&str, Placement); 5] = [
    ("Far fewer", Placement::Start),
    ("Fewer", Placement::Percent(25.0)),
    ("As expected", Placement::Percent(50.0)),
    ("More", Placement::Percent(75.0)),
    ("Far more", Placement::End),
];

pub const ROOT_CLASS: &str = "space-y-1";
pub const ROW_CLASS: &str = "grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 border-b py-2 sm:grid-cols-[7rem_6.5rem_minmax(0,1fr)_7.5rem]";
pub const NAME_CLASS: &str = "flex items-center gap-2 text-sm font-medium";
pub const NAME_DOT_CLASS: &str = "h-2.5 w-2.5 shrink-0 rounded-full";
pub const NUMBERS_CLASS: &str =
    "tabular text-right text-xs leading-snug text-muted-foreground sm:text-left";
pub const PULLED_CLASS: &str = "text-sm font-semibold text-foreground";
pub const PLOT_CLASS: &str = "relative col-span-2 h-9 sm:col-span-1";
pub const BAND_CLASS: &str = "absolute inset-y-2 rounded-md bg-foreground/10";
pub const CENTRE_CLASS: &str = "absolute inset-y-1 w-px bg-foreground/35";
pub const STEM_CLASS: &str = "absolute top-1/2 h-0.5 -translate-y-1/2 rounded-full opacity-60";
pub const DOT_CLASS: &str = "absolute top-1/2 rounded-full border-2 border-background";
pub const STATUS_NORMAL_CLASS: &str = "hidden text-right text-xs sm:block text-muted-foreground";
pub const STATUS_UNUSUAL_CLASS: &str =
    "hidden text-right text-xs sm:block font-medium text-foreground";
pub const AXIS_ROW_CLASS: &str =
    "hidden gap-x-4 sm:grid sm:grid-cols-[7rem_6.5rem_minmax(0,1fr)_7.5rem]";
pub const AXIS_CLASS: &str = "relative col-start-3 h-5 text-[10px] text-muted-foreground";
pub const AXIS_LABEL_CLASS: &str = "absolute whitespace-nowrap";
pub const CAPTION_CLASS: &str = "pt-2 text-xs text-muted-foreground";
pub const VERDICT_CLASS: &str = "pt-3 text-xs text-muted-foreground";
pub const VERDICT_STRONG_CLASS: &str = "font-medium text-foreground";

pub const CAPTION: &str = "The shaded area is the normal range of luck for that tier.";
pub const ALL_NORMAL: &str = "Every tier is within the normal range.";

pub const fn status_text(status: LuckStatus) -> &'static str {
    match status {
        LuckStatus::Low => "Unusually low",
        LuckStatus::Normal => "Normal",
        LuckStatus::High => "Unusually high",
    }
}

pub fn pulled(count: &str) -> String {
    format!("{count} pulled")
}

pub fn expected(count: &str) -> String {
    format!("{count} expected")
}

pub fn some_unusual(tiers: &str) -> String {
    format!("Outside the normal range: {tiers}.")
}

/// What a row is called. `pulled` and `expected` come with their word already, so it is read twice,
/// as in the TypeScript app.
pub fn group_label(tier: &str, pulled: &str, expected: &str, status: &str) -> String {
    format!("{tier}: {pulled} pulled, {expected} expected. {status}.")
}
