//! Names, images and rarities of everything in CS2, from ByMykel's public item data, and the
//! decoding of raw Game Coordinator items with it.

mod build;
mod config;
mod describe;
mod load;
#[cfg(test)]
mod load_tests;
mod project;
mod records;
mod skin;

use std::collections::HashMap;
use std::sync::Arc;

use indexmap::IndexMap;
use oi_core::storage::config::{IMAGE_SIZE_SUFFIX, STEAM_ECONOMY_IMAGE_MARKER};
use oi_core::tradeup::config::WEAR_BANDS;

pub use describe::DescribedItem;
pub use load::CatalogError;
pub use records::SpecialRecord;
pub use skin::{CollectionRef, Skin, wear_name_for};

use config::{DEFAULT_MAX_FLOAT, DEFAULT_MIN_FLOAT};
use records::{GraffitiRecord, NamedRecord, Paint, Rarity};

/// Which skin record an item with paint resolves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SkinKey {
    weapon_id: u32,
    paint: Paint,
    is_stat_trak: bool,
    is_souvenir: bool,
    /// Place in `WEAR_BANDS`.
    wear: usize,
}

fn wear_band(name: &str) -> Option<usize> {
    WEAR_BANDS.iter().position(|band| band.name == name)
}

/// The skins one collection yields at one rarity.
#[derive(Debug)]
struct OutcomePool {
    rarity_id: Arc<str>,
    is_stat_trak: bool,
    skins: Vec<Arc<Skin>>,
}

/// What market listings read per hash name; the full record is not kept for this.
#[derive(Debug)]
struct Look {
    image: Option<Arc<str>>,
    rarity: Option<Arc<Rarity>>,
    category: Option<Arc<str>>,
}

impl Look {
    fn new(record: &NamedRecord, category: Option<Arc<str>>) -> Self {
        Self {
            image: record.image.clone(),
            rarity: record.rarity.clone(),
            category,
        }
    }
}

/// How a market item looks, for listing it without an owned copy (the watchlist).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarketItemLook {
    pub image_url: Option<String>,
    pub rarity_color: Option<String>,
}

/// A knife or glove outcome of a covert trade-up, resolved for a StatTrak flag and float.
#[derive(Clone, Debug, PartialEq)]
pub struct SpecialOutcome {
    pub name: Arc<str>,
    pub market_hash_name: Arc<str>,
    pub image_url: Option<String>,
    pub min_float: Option<f64>,
    pub max_float: Option<f64>,
    /// `None` when the item is unpainted (vanilla).
    pub wear_name: Option<&'static str>,
}

/// Read-only once built, and shared behind an [`Arc`].
#[derive(Debug)]
pub struct Catalog {
    skin_by_key: HashMap<SkinKey, Arc<Skin>>,
    /// Skin id to its records, one per wear and StatTrak flag, without souvenirs.
    variants_by_skin: HashMap<Arc<str>, Vec<Arc<Skin>>>,
    /// Vanilla knives and gloves carry no rarity of their own; they share their category's skin
    /// tier.
    rarity_by_category: HashMap<Arc<str>, Arc<Rarity>>,
    pools_by_collection: HashMap<Arc<str>, Vec<OutcomePool>>,
    specials_by_skin: HashMap<Arc<str>, Vec<Arc<SpecialRecord>>>,
    looks: IndexMap<Arc<str>, Look>,
    generic_by_def: HashMap<u32, Arc<NamedRecord>>,
    category_by_def: HashMap<u32, &'static str>,
    sticker_by_kit: HashMap<u32, Arc<NamedRecord>>,
    patch_by_kit: HashMap<u32, Arc<NamedRecord>>,
    keychain_by_id: HashMap<u32, Arc<NamedRecord>>,
    highlight_by_id: HashMap<u32, Arc<NamedRecord>>,
    music_by_id: HashMap<u32, Arc<NamedRecord>>,
    graffiti_by_kit: HashMap<u32, Vec<GraffitiRecord>>,
}

fn sized_image(url: Option<&str>) -> Option<String> {
    let url = url.filter(|url| !url.is_empty())?;
    let suffix = if url.contains(STEAM_ECONOMY_IMAGE_MARKER) {
        IMAGE_SIZE_SUFFIX
    } else {
        ""
    };
    Some(format!("{url}{suffix}"))
}

impl Catalog {
    pub fn skin_image(&self, market_hash_name: &str) -> Option<String> {
        sized_image(self.looks.get(market_hash_name)?.image.as_deref())
    }

    /// Image and rarity colour of a market item; `None` when the catalog doesn't know the name.
    pub fn market_item(&self, market_hash_name: &str) -> Option<MarketItemLook> {
        let look = self.looks.get(market_hash_name)?;
        let rarity = look.rarity.as_ref().or_else(|| {
            let category = look.category.as_ref()?;
            self.rarity_by_category.get(category)
        });
        Some(MarketItemLook {
            image_url: sized_image(look.image.as_deref()),
            rarity_color: rarity.and_then(|rarity| rarity.color.as_deref().map(str::to_owned)),
        })
    }

    /// Every market hash name the catalog knows, for search.
    pub fn market_hash_names(&self) -> impl ExactSizeIterator<Item = &Arc<str>> {
        self.looks.keys()
    }

    /// The skins of a collection a trade-up into `rarity_id` can yield, one record each.
    pub fn trade_up_outputs(
        &self,
        collection_id: &str,
        rarity_id: &str,
        is_stat_trak: bool,
    ) -> &[Arc<Skin>] {
        let pools = self.pools_by_collection.get(collection_id);
        pools
            .into_iter()
            .flatten()
            .find(|pool| pool.is_stat_trak == is_stat_trak && &*pool.rarity_id == rarity_id)
            .map_or(&[], |pool| &pool.skins)
    }

    /// Knives and gloves dropped by the cases that contain this skin.
    pub fn specials_for(&self, skin_id: &str) -> &[Arc<SpecialRecord>] {
        self.specials_by_skin
            .get(skin_id)
            .map_or(&[], Vec::as_slice)
    }

    /// The knife or glove listing for a StatTrak flag, with its wear resolved from the inputs'
    /// average float. An item with no such listing falls back to the other kind.
    pub fn resolve_special(
        &self,
        special: &SpecialRecord,
        is_stat_trak: bool,
        average_float: f64,
    ) -> Option<SpecialOutcome> {
        let variants = self.variants_by_skin.get(&special.id)?;
        let has_flag = variants.iter().any(|v| v.is_stat_trak == is_stat_trak);
        let candidates = || {
            let wanted = move |skin: &&Arc<Skin>| !has_flag || skin.is_stat_trak == is_stat_trak;
            variants.iter().filter(wanted)
        };
        let range = candidates().find(|skin| skin.min_float.is_some());
        let min_float = range.and_then(|skin| skin.min_float);
        let max_float = range.and_then(|skin| skin.max_float);
        let min = min_float.unwrap_or(DEFAULT_MIN_FLOAT);
        let max = max_float.unwrap_or(DEFAULT_MAX_FLOAT);
        let is_painted = candidates().any(|skin| skin.wear.is_some());
        let wear_name = is_painted.then(|| wear_name_for(min + average_float * (max - min)));
        let variant =
            candidates().find(|skin| wear_name.is_none() || skin.wear_name() == wear_name)?;
        let hash = variant.named.market_hash_name.clone();
        let image = variant.named.image.as_ref().or(special.image.as_ref());
        Some(SpecialOutcome {
            name: Arc::clone(&variant.named.name),
            market_hash_name: hash.filter(|hash| !hash.is_empty())?,
            image_url: sized_image(image.map(|image| &**image)),
            min_float,
            max_float,
            wear_name,
        })
    }

    /// The record of the same skin at the exterior `float` falls in.
    pub fn resolve_wear(&self, skin: &Skin, float: f64) -> Option<&Arc<Skin>> {
        self.skin_by_key.get(&SkinKey {
            weapon_id: skin.weapon_id?,
            paint: skin.paint,
            is_stat_trak: skin.is_stat_trak,
            is_souvenir: skin.is_souvenir,
            wear: wear_band(wear_name_for(float))?,
        })
    }
}
