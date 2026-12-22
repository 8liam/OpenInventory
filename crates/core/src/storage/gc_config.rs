//! Item definitions, attributes and message ids of the CS2 Game Coordinator.

pub const CS2_APP_ID: u32 = 730;

/// Item definition indexes the app treats specially.
pub mod item_def {
    pub const STICKER: u32 = 1209;
    pub const PATCH: u32 = 4609;
    pub const SEALED_GRAFFITI: u32 = 1348;
    pub const GRAFFITI: u32 = 1349;
    pub const CHARM: u32 = 1355;
    pub const STORAGE_UNIT: u32 = 1201;
    pub const MUSIC_KIT: u32 = 1314;
}

/// GC message ids sent without a wrapper in globaloffensive.
pub mod gc_message {
    pub const NAME_ITEM: u32 = 1006;
    pub const OPEN_CRATE: u32 = 2534;
    pub const LOAD_TERMINAL_OFFER: u32 = 2536;
}

/// Raw GC attribute ids (item attribute definition indexes).
pub mod gc_attribute {
    pub const KILL_EATER: u32 = 80;
    pub const MUSIC_ID: u32 = 166;
    pub const SPRAY_TINT_ID: u32 = 233;
    pub const KEYCHAIN_ID: u32 = 299;
    pub const KEYCHAIN_PATTERN: u32 = 306;
    pub const KEYCHAIN_HIGHLIGHT: u32 = 314;
    pub const KEYCHAIN_STICKER: u32 = 321;
    pub const QUEST_POINTS_REMAINING: u32 = 169;
    pub const EXPIRATION_DATE: u32 = 183;
    pub const PURCHASE_PRICE: u32 = 316;
}

/// A Terminal reports this many points once it is showing its final offer.
pub const FINAL_OFFER_POINTS: u32 = 4_294_967_291;

pub const SOUVENIR_QUALITY: u32 = 12;

/// GC ItemCustomizationNotification id confirming a crate/Terminal was opened.
pub const UNLOCK_CRATE_NOTIFICATION: u32 = 1007;

/// GC ItemCustomizationNotification ids used to confirm storage unit moves.
pub mod casket_notification {
    pub const CONTENTS: u32 = 1012;
    pub const TOO_FULL: u32 = 1011;
    pub const ADDED: u32 = 1013;
    pub const REMOVED: u32 = 1014;
    pub const INVENTORY_FULL: u32 = 1015;
}

/// The GC lists placeholder ("default") items whose ids have the top four bits set
/// (0xF000…), with the def index in the low bits. Real assets have small ids.
pub mod placeholder_item_id {
    pub const SHIFT_BITS: u32 = 60;
    pub const TOP_NIBBLE: u64 = 0xf;
}
