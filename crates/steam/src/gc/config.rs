use std::time::Duration;

pub(crate) use oi_core::storage::gc_config::CS2_APP_ID;

/// The game version we claim in the GC hello.
pub(super) const HELLO_VERSION: u32 = 2_000_244;
/// Pause between starting to play and the first hello.
pub(super) const HELLO_START: Duration = Duration::from_millis(500);
/// The wait after the first hello; it doubles after each one up to the maximum.
pub(super) const HELLO_RETRY_MIN: Duration = Duration::from_secs(2);
pub(super) const HELLO_RETRY_MAX: Duration = Duration::from_secs(60);

/// Shared object type of inventory items.
pub(super) const SO_TYPE_ITEM: i32 = 1;

/// How long the GC gets to load a storage unit.
pub(super) const CASKET_LOAD_TIMEOUT: Duration = Duration::from_secs(30);
/// CasketContents in EGCItemCustomizationNotification.
pub(super) const NOTIFICATION_CASKET_CONTENTS: u32 = 1012;

pub(super) const DEF_INDEX_STORAGE_UNIT: u32 = 1201;

/// Ids of the item attributes we read.
pub(super) mod attribute {
    pub const PAINT_INDEX: u32 = 6;
    pub const PAINT_SEED: u32 = 7;
    pub const PAINT_WEAR: u32 = 8;
    pub const TRADABLE_AFTER: u32 = 75;
    pub const KILL_EATER: u32 = 80;
    pub const KILL_EATER_SCORE_TYPE: u32 = 81;
    pub const CUSTOM_NAME: u32 = 111;
    /// Stickers have four attributes per slot from here on: id, wear, scale, rotation.
    pub const STICKER_FIRST: u32 = 113;
    pub const QUEST_ID: u32 = 168;
    pub const CASKET_ITEM_COUNT: u32 = 270;
    pub const CASKET_ID_LOW: u32 = 272;
    pub const CASKET_ID_HIGH: u32 = 273;
    /// Two per slot: x, y.
    pub const STICKER_OFFSET_FIRST: u32 = 278;
    /// One per slot.
    pub const STICKER_SCHEMA_FIRST: u32 = 290;
}
pub(super) const STICKER_SLOTS: u32 = 6;
