use std::time::Duration;

use oi_core::cases::types::CaseTier;

/// The Steam Community page the inventory history is read from.
pub(super) mod history_api {
    use super::Duration;

    pub const ORIGIN: &str = "https://steamcommunity.com";
    pub const APP_ID: &str = "730";
    pub const LANGUAGE: &str = "english";
    pub const LOGIN_PATH: &str = "/login";
    /// Pause between pages; Steam throttles this endpoint aggressively.
    pub const PAGE_GAP: Duration = Duration::from_millis(2_500);
    /// Wait before retrying after a 429.
    pub const RATE_LIMIT_BACKOFF: Duration = Duration::from_secs(15);
    pub const MAX_RATE_LIMIT_RETRIES: u32 = 8;
    pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
    pub const TOO_MANY_REQUESTS: u16 = 429;
}

/// Classes in the history markup Steam returns inside the JSON page.
pub(super) mod history_class {
    pub const ROW: &str = "tradehistoryrow";
    pub const DATE: &str = "tradehistory_date";
    pub const TIME: &str = "tradehistory_timestamp";
    pub const DESCRIPTION: &str = "tradehistory_event_description";
    pub const ITEM_GROUP: &str = "tradehistory_items";
    pub const SIGN: &str = "tradehistory_items_plusminus";
    pub const ITEM: &str = "history_item";
    pub const ITEM_NAME: &str = "history_item_name";
}

pub(super) const SIGN_GAINED: &str = "+";
pub(super) const SIGN_LOST: &str = "-";

pub(super) const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// English event wording; classification depends on `l=english`.
pub(super) mod event_text {
    pub const UNLOCKED: &str = "Unlocked a container";
    pub const CRAFTED: &str = "Crafted";
    pub const DROPS: [&str; 2] = ["Earned a new rank and got a drop", "Got an item drop"];
}

/// Categories of an item description's tags.
pub(super) mod tag_category {
    pub const RARITY: &str = "Rarity";
    pub const TYPE: &str = "Type";
    pub const EXTERIOR: &str = "Exterior";
    pub const QUALITY: &str = "Quality";
    pub const ITEM_SET: &str = "ItemSet";
}

/// Values of the Type tag.
pub(super) mod item_type {
    pub const WEAPON_CASE: &str = "CSGO_Type_WeaponCase";
    pub const CASE_KEY: &str = "CSGO_Tool_WeaponCase_KeyTag";
    pub const STICKER_TOOL: &str = "CSGO_Tool_Sticker";
    pub const GLOVES: &str = "Type_Hands";
    pub const KNIFE: &str = "CSGO_Type_Knife";
    /// Weapon categories a case can drop (everything under CSGO_Type_ except tools and cases).
    pub const WEAPON_PREFIX: &str = "CSGO_Type_";
}

pub(super) const STAT_TRAK_QUALITY: &str = "StatTrak™";
pub(super) const SOUVENIR_NAME: &str = "Souvenir";
/// Collection packages (e.g. Anubis) hold non-souvenir skins of mixed rarity; they are not cases.
pub(super) const COLLECTION_PACKAGE_NAME: &str = "Collection Package";
pub(super) const STAR: &str = "★";

pub(super) const TRADE_UP_INPUT_COUNTS: [usize; 2] = [10, 5];

pub(super) const COVERT_COLOR: &str = "eb4b4b";
/// Steam gives knives and gloves the covert colour.
pub(super) const GOLD_COLOR: &str = COVERT_COLOR;

/// A rarity shown in stats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RarityBucket {
    /// `None` counts everything else.
    pub tier: Option<CaseTier>,
    pub label: &'static str,
    pub color: &'static str,
}

/// Best first.
pub(super) const RARITY_BUCKETS: [RarityBucket; 6] = [
    RarityBucket {
        tier: Some(CaseTier::Gold),
        label: "Gold",
        color: "d4af37",
    },
    RarityBucket {
        tier: Some(CaseTier::Covert),
        label: "Covert",
        color: COVERT_COLOR,
    },
    RarityBucket {
        tier: Some(CaseTier::Classified),
        label: "Classified",
        color: "d32ce6",
    },
    RarityBucket {
        tier: Some(CaseTier::Restricted),
        label: "Restricted",
        color: "8847ff",
    },
    RarityBucket {
        tier: Some(CaseTier::MilSpec),
        label: "Mil-Spec",
        color: "4b69ff",
    },
    RarityBucket {
        tier: None,
        label: "Other",
        color: "9ca3af",
    },
];

pub(super) const ECONOMY_IMAGE_BASE: &str =
    "https://community.fastly.steamstatic.com/economy/image/";

pub(super) const TOP_ITEM_COUNT: usize = 10;
pub(super) const TOP_CASE_COUNT: usize = 8;
pub(super) const RECENT_COUNT: usize = 12;
pub(super) const RAREST_COUNT: usize = 8;

/// A finished history is topped up with newer events when this old.
pub(super) const STALE_AFTER: Duration = Duration::from_secs(15 * 60);
