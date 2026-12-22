use std::sync::Arc;

use oi_core::tradeup::config::{WEAR_BANDS, WORST_WEAR_BAND};

use super::config::{DEFAULT_MAX_FLOAT, DEFAULT_MIN_FLOAT};
use super::records::{NamedRecord, Paint, SkinRecord};

/// The exterior a float falls in.
pub fn wear_name_for(float: f64) -> &'static str {
    WEAR_BANDS
        .iter()
        .find(|band| float < band.max)
        .unwrap_or(&WORST_WEAR_BAND)
        .name
}

/// A collection a skin belongs to.
#[derive(Clone, Debug)]
pub struct CollectionRef {
    pub id: Arc<str>,
    pub name: Arc<str>,
}

/// One wear of one skin, with everything a trade-up needs to know about it.
#[derive(Debug)]
pub struct Skin {
    pub(super) named: NamedRecord,
    pub(super) paint: Paint,
    pub(super) weapon_id: Option<u32>,
    pub(super) min_float: Option<f64>,
    pub(super) max_float: Option<f64>,
    pub(super) wear: Option<Arc<str>>,
    pub skin_id: Option<Arc<str>>,
    pub collections: Vec<CollectionRef>,
    pub is_stat_trak: bool,
    pub is_souvenir: bool,
}

impl Skin {
    pub(super) fn new(record: SkinRecord, collections: Vec<CollectionRef>) -> Self {
        Self {
            named: NamedRecord {
                name: record.name,
                def_index: None,
                image: record.image,
                video: None,
                market_hash_name: record.market_hash_name,
                category: record.category,
                rarity: record.rarity,
            },
            paint: record.paint_index,
            weapon_id: record.weapon.and_then(|weapon| weapon.weapon_id),
            min_float: record.min_float,
            max_float: record.max_float,
            wear: record.wear.and_then(|wear| wear.name),
            skin_id: record.skin_id,
            collections,
            is_stat_trak: record.stattrak == Some(true),
            is_souvenir: record.souvenir == Some(true),
        }
    }

    pub fn name(&self) -> &str {
        &self.named.name
    }

    pub fn market_hash_name(&self) -> Option<&str> {
        self.named.market_hash_name.as_deref()
    }

    pub fn wear_name(&self) -> Option<&str> {
        self.wear.as_deref()
    }

    /// Empty when the data gives none.
    pub fn rarity_id(&self) -> &str {
        let rarity = self.named.rarity.as_ref();
        rarity
            .and_then(|rarity| rarity.id.as_deref())
            .unwrap_or_default()
    }

    pub fn rarity_color(&self) -> Option<&str> {
        self.named.rarity.as_ref()?.color.as_deref()
    }

    /// The skin's float range; trade-ups scale each input's float into it.
    pub fn float_range(&self) -> (f64, f64) {
        (
            self.min_float.unwrap_or(DEFAULT_MIN_FLOAT),
            self.max_float.unwrap_or(DEFAULT_MAX_FLOAT),
        )
    }
}
