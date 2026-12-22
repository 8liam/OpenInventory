//! The records of the public item data, cut down to what the server reads.
//!
//! The data is made by hand elsewhere, so nearly everything may be missing or `null`.

use std::sync::Arc;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

type Text = Arc<str>;

#[derive(Clone, Debug, Deserialize)]
pub struct Rarity {
    pub id: Option<Text>,
    pub name: Option<Text>,
    /// With its `#`.
    pub color: Option<Text>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct Label {
    pub(super) name: Option<Text>,
}

/// What every kind of record has.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct NamedRecord {
    pub(super) name: Text,
    /// A definition index, or the id of a sticker, charm, music kit or highlight.
    #[serde(default, deserialize_with = "index")]
    pub(super) def_index: Option<u32>,
    pub(super) image: Option<Text>,
    /// Highlight reel (souvenir charms only).
    pub(super) video: Option<Text>,
    pub(super) market_hash_name: Option<Text>,
    pub(super) category: Option<Label>,
    pub(super) rarity: Option<Arc<Rarity>>,
}

/// The paint of a skin record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Paint {
    /// The record says nothing about paint.
    #[default]
    Unknown,
    /// Vanilla knives say `null`.
    Vanilla,
    Kit(u32),
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct WeaponRef {
    pub(super) weapon_id: Option<u32>,
}

/// One wear of one skin. Every field is named here instead of flattening [`NamedRecord`], because
/// there are over twenty thousand of these and flattening reads each one twice.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct SkinRecord {
    pub(super) name: Text,
    pub(super) image: Option<Text>,
    pub(super) market_hash_name: Option<Text>,
    pub(super) category: Option<Label>,
    pub(super) rarity: Option<Arc<Rarity>>,
    pub(super) weapon: Option<WeaponRef>,
    #[serde(default, deserialize_with = "paint")]
    pub(super) paint_index: Paint,
    pub(super) stattrak: Option<bool>,
    pub(super) souvenir: Option<bool>,
    pub(super) wear: Option<Label>,
    pub(super) min_float: Option<f64>,
    pub(super) max_float: Option<f64>,
    pub(super) skin_id: Option<Text>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct IdRef {
    pub(super) id: Text,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct CollectionRecord {
    pub(super) id: Text,
    pub(super) name: Text,
    pub(super) contains: Vec<IdRef>,
}

/// A knife or glove a case can drop (an entry of a crate's `contains_rare`).
#[derive(Clone, Debug, Deserialize)]
pub struct SpecialRecord {
    pub id: Text,
    pub name: Text,
    pub image: Option<Text>,
    /// Doppler-family phase ("Phase 1", "Ruby", ...); `None` for other finishes.
    pub phase: Option<Text>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct CrateRecord {
    #[serde(flatten)]
    pub(super) named: NamedRecord,
    pub(super) contains: Option<Vec<IdRef>>,
    pub(super) contains_rare: Option<Vec<SpecialRecord>>,
}

#[derive(Clone, Debug, Deserialize)]
struct TintRecord {
    #[serde(default)]
    id: Value,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct GraffitiRecord {
    #[serde(flatten)]
    pub(super) named: NamedRecord,
    tint: Option<TintRecord>,
}

impl GraffitiRecord {
    /// Whether the record is for an item with this tint attribute. The data names its tints
    /// ("brick_red"), and a name never equals the Game Coordinator's number.
    pub(super) fn has_tint(&self, tint: Option<u32>) -> bool {
        let id = self.tint.as_ref().map_or(&Value::Null, |tint| &tint.id);
        match tint {
            None => id.is_null(),
            Some(tint) => id.as_u64() == Some(u64::from(tint)),
        }
    }
}

/// `Number(value)` of an index, which the data writes as text in some files.
fn to_index(value: &Value) -> Option<u32> {
    match value {
        Value::String(text) => text.trim().parse().ok(),
        other => u32::try_from(other.as_u64()?).ok(),
    }
}

fn index<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u32>, D::Error> {
    Ok(to_index(&Value::deserialize(deserializer)?))
}

fn paint<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Paint, D::Error> {
    let value = Value::deserialize(deserializer)?;
    Ok(to_index(&value).map_or(Paint::Vanilla, Paint::Kit))
}
