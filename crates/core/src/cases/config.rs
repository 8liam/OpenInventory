use std::time::Duration;

use super::types::{CaseTier, OpeningKind};

/// How often to refresh while a history sync is running.
pub const POLL_INTERVAL: Duration = Duration::from_millis(2_500);
/// Slice colour for openings whose rarity Steam did not record: neutral, so it reads as "no data".
pub const UNKNOWN_RARITY_COLOR: &str = "8b8b94";

pub const DEFAULT_OPENING_KIND: OpeningKind = OpeningKind::Case;

/// Published weapon-case odds in percent, at the linked disclosure's precision.
pub const fn case_drop_odds(tier: CaseTier) -> f64 {
    match tier {
        CaseTier::MilSpec => 79.923,
        CaseTier::Restricted => 15.985,
        CaseTier::Classified => 3.197,
        CaseTier::Covert => 0.639,
        CaseTier::Gold => 0.256,
    }
}

/// Chart axis for the odds comparison, in standard deviations from the expected count.
pub mod luck_axis {
    /// Ordinary luck stays within this distance of the expected count.
    pub const NORMAL_RANGE: f64 = 2.0;
    /// The axis runs this far either side of the expected count; points beyond are clamped.
    pub const HALF_WIDTH: f64 = 3.0;
}

/// Kinds whose items can be StatTrak; the counter is noise everywhere else.
pub const STATTRAK_KINDS: [OpeningKind; 2] = [OpeningKind::Case, OpeningKind::Souvenir];

/// Row counts the placeholder panels draw; they match the most the server returns per list.
pub mod skeleton {
    pub const RARITY_ROWS: usize = 6;
    pub const RAREST_ROWS: usize = 8;
    pub const TOP_ROWS: usize = 10;
    pub const SOURCE_ROWS: usize = 8;
    pub const RECENT_ROWS: usize = 12;
}
