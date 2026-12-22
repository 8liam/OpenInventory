use crate::icons::{self, IconRef};
use oi_core::items::highlights_types::HighlightKind;

pub const TIER_ICON: IconRef = &icons::GEM;
pub const TIER_ICON_SIZE: u32 = 12;
pub const TIER_PREFIX: &str = "T";
/// Marks a highlighted item without a pattern tier (float or craft only) in the Highlights column.
pub const MARKER_ICON: IconRef = &icons::SPARKLE;
pub const MARKER_ICON_SIZE: u32 = 13;
pub const LABEL_SEPARATOR: &str = ", ";

/// A card has room to grow, so its chips wrap rather than fold.
pub const WRAP_LINE_CLASS: &str = "mt-1 flex min-w-0 flex-wrap items-center gap-1";
pub const LINE_CLASS: &str =
    "@container mt-1 flex min-w-0 flex-nowrap items-center gap-1 overflow-hidden";
pub const FOLDED_CLASS: &str = "hidden";
/// How many chips fit is decided by the width of the name column itself (a container query),
/// not the viewport: one chip always, a second from 220px, a third from 320px. The rest fold
/// into `+N`. Index i styles chip i; chips past the end are always folded.
pub const CHIP_VISIBILITY: [&str; 3] = [
    "",
    "hidden @min-[220px]:inline-flex",
    "hidden @min-[320px]:inline-flex",
];
/// `+N` for the chips folded at each width: index i is the badge shown while i + 1 chips fit.
pub const MORE_VISIBILITY: [&str; 3] = [
    "@min-[220px]:hidden",
    "hidden @min-[220px]:inline-flex @min-[320px]:hidden",
    "hidden @min-[320px]:inline-flex",
];
pub const MORE_CLASS: &str = "tabular shrink-0";

pub const TIER_CLASS: &str =
    "tabular inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-[11px]";

/// Badge classes by tier number: T1 is solid accent and lower tiers fade out.
pub const fn tier_style(tier: u32) -> &'static str {
    match tier {
        1 => "bg-accent font-semibold text-accent-foreground",
        2 => "bg-accent/35 font-medium text-foreground",
        3 => "bg-muted text-foreground/80",
        _ => "bg-muted text-muted-foreground",
    }
}

pub const fn kind_icon(kind: HighlightKind) -> IconRef {
    match kind {
        HighlightKind::Float => &icons::RULER,
        HighlightKind::Pattern => &icons::FINGERPRINT,
        HighlightKind::Craft => &icons::STICKER,
    }
}
