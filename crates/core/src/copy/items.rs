use crate::items::patterns::types::PatternTierMatch;

strings! {
    TITLE = "Items";
    DESCRIPTION = "Everything you own across inventory and storage units.";
    ALL_LOCATIONS = "All locations";
    ALL_TYPES = "All types";
    HIGHLIGHTS_ONLY = "Highlights only";
    HIGHLIGHTS = "Highlights";
    ACCOUNT_FILTER_LABEL = "Filter by account";
    ANY_ACCOUNT = "Any account";
    CLEAR_FILTERS = "Clear filters";
    NO_MATCHES = "No items match these filters";
    NO_HIGHLIGHT_MATCHES = "No highlights match these filters";
    NO_MATCHES_BODY = "Try a different search, or clear the filters to see everything.";
    NO_ITEMS = "No items in this account yet.";
}

pub fn more_highlights(count: usize) -> String {
    format!("+{count}")
}

/// The parts of a pattern tier match that its wording needs.
#[derive(Debug, Clone, Copy)]
pub struct TierCopy<'a> {
    pub weapon: &'a str,
    pub finish: &'a str,
    pub group: &'a str,
    pub tier: u32,
    pub tier_count: u32,
}

impl From<&PatternTierMatch> for TierCopy<'_> {
    fn from(tier: &PatternTierMatch) -> Self {
        Self {
            weapon: tier.weapon,
            finish: tier.finish,
            group: tier.group,
            tier: tier.tier,
            tier_count: tier.tier_count,
        }
    }
}

pub fn tier_description(tier: TierCopy) -> String {
    let TierCopy {
        weapon,
        finish,
        group,
        tier,
        tier_count,
    } = tier;
    format!("Tier {tier} of {tier_count} for {weapon} {finish} ({group})")
}

/// The tier without the skin's name, for places already headed by it.
pub fn tier_rank(tier: TierCopy) -> String {
    let TierCopy {
        group,
        tier,
        tier_count,
        ..
    } = tier;
    format!("Tier {tier} of {tier_count} ({group})")
}

pub mod tiers_help {
    strings! {
        TRIGGER = "About highlights and tiers";
        TITLE = "Highlights and tiers";
        INTRO = "A highlight is something that can make one copy of a skin worth more than another. Each one shows as a chip under the item name:";
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct SignalCopy {
        pub label: &'static str,
        pub text: &'static str,
    }

    pub const SIGNALS: [SignalCopy; 3] = [
        SignalCopy {
            label: "Float",
            text: "the float sits in the lowest or highest 3% of the skin's range.",
        },
        SignalCopy {
            label: "Pattern",
            text: "the seed or phase is on a community tier list. It also gets a tier badge, T1 being the most valuable for that weapon and finish.",
        },
        SignalCopy {
            label: "Sticker craft",
            text: "a rare sticker or charm is applied.",
        },
    ];

    pub const POINTS: [&str; 3] = [
        "The same seed can sit in a different tier on a different weapon.",
        "Tiers ignore float, stickers and price.",
        "Sorting by Highlights lists T1 first, then other highlights, then by price. Highlights only hides everything else.",
    ];
}
