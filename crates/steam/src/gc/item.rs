//! An inventory item, in the exact JSON shape the app has always stored storage units in.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::item_json as json;

/// A 64-bit asset id. JSON and SQLite hold it as decimal text, because JavaScript can't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub u64);

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for ItemId {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

/// Seconds since 1970. JSON holds it as `Date.toISOString()` writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct GcTime(pub i64);

/// Raw attribute bytes. JSON holds them the way Node writes a Buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueBytes(pub Vec<u8>);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GcAttribute {
    pub def_index: Option<u32>,
    pub value: Option<u32>,
    pub value_bytes: Option<ValueBytes>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GcEquipped {
    pub new_class: Option<u32>,
    pub new_slot: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GcSticker {
    pub slot: u32,
    pub sticker_id: u32,
    #[serde(serialize_with = "json::number")]
    pub wear: Option<f64>,
    #[serde(serialize_with = "json::number")]
    pub scale: Option<f64>,
    #[serde(serialize_with = "json::number")]
    pub rotation: Option<f64>,
    #[serde(serialize_with = "json::number")]
    pub offset_x: Option<f64>,
    #[serde(serialize_with = "json::number")]
    pub offset_y: Option<f64>,
}

/// CSOEconItem plus the fields globaloffensive derives from its attributes.
///
/// The field order is the key order in the stored JSON. Fields Steam did not send are `null`;
/// derived fields that don't apply are left out. Reading ignores keys it does not know and
/// accepts missing ones, so units stored by any version load.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GcItem {
    #[serde(default)]
    pub attribute: Vec<GcAttribute>,
    #[serde(default)]
    pub equipped_state: Vec<GcEquipped>,
    pub id: ItemId,
    pub account_id: Option<u32>,
    /// Packed position; `position` below is the readable part of it.
    pub inventory: Option<u32>,
    pub def_index: u32,
    pub quantity: Option<u32>,
    pub level: Option<u32>,
    pub quality: Option<u32>,
    pub flags: Option<u32>,
    pub origin: Option<u32>,
    pub custom_name: Option<String>,
    pub custom_desc: Option<String>,
    pub interior_item: Option<Box<GcItem>>,
    pub in_use: Option<bool>,
    pub style: Option<u32>,
    pub original_id: Option<ItemId>,
    pub rarity: Option<u32>,

    /// 0 for items the player has not acknowledged yet. Absent on an `interior_item`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
    /// The storage unit (or Terminal) this item is in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub casket_id: Option<ItemId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paint_index: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paint_seed: Option<u32>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "json::number",
        default
    )]
    pub paint_wear: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tradable_after: Option<GcTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kill_eater_value: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kill_eater_score_type: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quest_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stickers: Option<Vec<GcSticker>>,
    /// Only on storage units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub casket_contained_item_count: Option<u32>,
}

impl GcItem {
    /// The value of the first attribute with this id.
    #[must_use]
    pub fn attribute_bytes(&self, def_index: u32) -> Option<&[u8]> {
        let attribute = self
            .attribute
            .iter()
            .find(|entry| entry.def_index == Some(def_index))?;
        attribute
            .value_bytes
            .as_ref()
            .map(|bytes| bytes.0.as_slice())
    }

    /// The same, read as a little-endian integer.
    #[must_use]
    pub fn attribute_u32(&self, def_index: u32) -> Option<u32> {
        self.attribute_bytes(def_index)?
            .first_chunk()
            .map(|bytes| u32::from_le_bytes(*bytes))
    }
}
