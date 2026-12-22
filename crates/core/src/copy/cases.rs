use super::nouns::{OPENING_NOUN, format_count};
use crate::cases::types::OpeningKind;

strings! {
    TITLE = "Case openings";
    DESCRIPTION = "Read from your Steam inventory history, so it only covers openings Steam still shows.";
    SYNC = "Sync history";
    SYNC_FAILED = "Couldn't start the history sync. Try again.";
    SYNCING = "Syncing";
    SYNC_STARTED = "Syncing history…";
    SYNC_PROGRESS = "pages read";
    EVENTS_FOUND = "new events";
    LAST_SYNC = "Last synced";
    FIRST_SYNC_HINT = "Pull your inventory history from Steam to see your opening stats. The first sync reads one page every few seconds, so a long history takes a while.";
    PARTIAL = "History is incomplete — sync to load older pages.";
    EMPTY = "No case openings found in your history yet.";
    EMPTY_OTHER = "No events found for this category in your history yet.";
    RARITY_TITLE = "What you pulled";
    UNKNOWN_RARITY = "Unknown rarity";
    STREAKS_TITLE = "Cases since last pull";
    ODDS_TITLE = "Your drops vs case odds";
    NO_CLASSIFIED = "No recognized case rarities in this history yet, so rates can't be compared.";
    NO_RECORDED_PULL = "No confirmed pull";
    UNCERTAIN_STREAK = "Unknown rarity in streak";
    RAREST_TITLE = "Rarest pulls";
    TOP_ITEMS_TITLE = "Most pulled";
    TIMES_SUFFIX = "×";
}

/// Labels for one kind of opening. `sources` is empty for kinds that have none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KindCopy {
    pub pill: &'static str,
    pub headline: &'static str,
    pub sources: &'static str,
    pub recent: &'static str,
}

pub mod kinds {
    use super::KindCopy;

    pub const CASE: KindCopy = KindCopy {
        pill: "Cases",
        headline: "Cases opened",
        sources: "Most opened cases",
        recent: "Latest openings",
    };
    pub const SOUVENIR: KindCopy = KindCopy {
        pill: "Souvenirs",
        headline: "Souvenir packages opened",
        sources: "Most opened packages",
        recent: "Latest openings",
    };
    pub const CAPSULE: KindCopy = KindCopy {
        pill: "Capsules",
        headline: "Capsules opened",
        sources: "Most opened capsules",
        recent: "Latest openings",
    };
    pub const TRADE_UP: KindCopy = KindCopy {
        pill: "Trade-ups",
        headline: "Trade-ups crafted",
        sources: "",
        recent: "Latest trade-ups",
    };
    pub const DROP: KindCopy = KindCopy {
        pill: "Drops",
        headline: "Drops received",
        sources: "",
        recent: "Latest drops",
    };
}

/// The labels of `kind`.
pub const fn kind_copy(kind: OpeningKind) -> &'static KindCopy {
    match kind {
        OpeningKind::Case => &kinds::CASE,
        OpeningKind::Souvenir => &kinds::SOUVENIR,
        OpeningKind::Capsule => &kinds::CAPSULE,
        OpeningKind::TradeUp => &kinds::TRADE_UP,
        OpeningKind::Drop => &kinds::DROP,
    }
}

/// Title of the monthly chart.
pub fn per_month(kind: &KindCopy) -> String {
    format!("{} per month", kind.pill)
}

pub mod stats {
    strings! {
        GOLD = "Gold";
        TO_FIRST_GOLD = "Cases to first gold";
        STAT_TRAK = "StatTrak";
        FIRST = "First";
        LATEST = "Latest";
    }
}

pub fn upper_bound(count: &str) -> String {
    format!("Up to {count}")
}

pub fn unclassified(count: usize) -> String {
    let openings = format_count(count, &OPENING_NOUN);
    format!("{openings} with an unknown rarity excluded from the rate comparison.")
}
