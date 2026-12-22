//! Turns the item data files into lookups.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use indexmap::IndexMap;

#[cfg(test)]
use super::config::file;
use super::config::{category, name_prefix};
use super::records::{
    CollectionRecord, CrateRecord, GraffitiRecord, NamedRecord, Paint, Rarity, SkinRecord,
    SpecialRecord,
};
use super::skin::{CollectionRef, Skin};
use super::{Catalog, Look, OutcomePool, SkinKey, wear_band};

/// The item data files, as [`Catalog::load`](super::Catalog::load) reads them.
#[derive(Debug, Default)]
pub(crate) struct CatalogFiles {
    pub(super) skins: Vec<SkinRecord>,
    pub(super) bases: Vec<NamedRecord>,
    pub(super) crates: Vec<CrateRecord>,
    pub(super) keys: Vec<NamedRecord>,
    pub(super) tools: Vec<NamedRecord>,
    pub(super) agents: Vec<NamedRecord>,
    pub(super) collectibles: Vec<NamedRecord>,
    pub(super) stickers: Vec<NamedRecord>,
    pub(super) patches: Vec<NamedRecord>,
    pub(super) graffiti: Vec<GraffitiRecord>,
    pub(super) keychains: Vec<NamedRecord>,
    pub(super) highlights: Vec<NamedRecord>,
    pub(super) music_kits: Vec<NamedRecord>,
    pub(super) collections: Vec<CollectionRecord>,
}

type Shared = Vec<Arc<NamedRecord>>;

fn share(records: Vec<NamedRecord>) -> Shared {
    records.into_iter().map(Arc::new).collect()
}

fn text(value: &Option<Arc<str>>) -> Option<&Arc<str>> {
    value.as_ref().filter(|text| !text.is_empty())
}

/// The last record with an index wins.
fn by_def_index<'a>(
    records: impl IntoIterator<Item = &'a Arc<NamedRecord>>,
) -> HashMap<u32, Arc<NamedRecord>> {
    records
        .into_iter()
        .filter_map(|record| Some((record.def_index?, Arc::clone(record))))
        .collect()
}

/// Definition index to category for non-skin items; earlier sources win.
fn categories_by_def(sources: &[(&'static str, &Shared)]) -> HashMap<u32, &'static str> {
    let mut index = HashMap::new();
    for (category, records) in sources {
        for def_index in records.iter().filter_map(|record| record.def_index) {
            index.entry(def_index).or_insert(*category);
        }
    }
    index
}

/// `skins_not_grouped` has no collection data; this joins it from the collections by skin id.
fn collections_by_skin(
    collections: Vec<CollectionRecord>,
) -> HashMap<Arc<str>, Vec<CollectionRef>> {
    let mut by_skin: HashMap<Arc<str>, Vec<CollectionRef>> = HashMap::new();
    for CollectionRecord { id, name, contains } in collections {
        for skin in contains {
            by_skin.entry(skin.id).or_default().push(CollectionRef {
                id: Arc::clone(&id),
                name: Arc::clone(&name),
            });
        }
    }
    by_skin
}

/// Skin id to the knives and gloves of every (non-souvenir) crate that contains it.
fn specials_by_skin(crates: &mut [CrateRecord]) -> HashMap<Arc<str>, Vec<Arc<SpecialRecord>>> {
    let mut by_skin: HashMap<Arc<str>, Vec<Arc<SpecialRecord>>> = HashMap::new();
    for crate_record in crates {
        let specials = crate_record.contains_rare.take().unwrap_or_default();
        let souvenir = crate_record
            .named
            .name
            .contains(name_prefix::SOUVENIR_PACKAGE);
        if specials.is_empty() || souvenir {
            continue;
        }
        let specials: Vec<_> = specials.into_iter().map(Arc::new).collect();
        for skin in crate_record.contains.take().unwrap_or_default() {
            let known = by_skin.entry(skin.id).or_default();
            // Only against earlier crates: one crate lists the phases of a Doppler under one id.
            let known_ids: HashSet<Arc<str>> = known
                .iter()
                .map(|special| Arc::clone(&special.id))
                .collect();
            let new = specials.iter().filter(|s| !known_ids.contains(&s.id));
            known.extend(new.cloned());
        }
    }
    by_skin
}

/// What is known by skin; filled one skin at a time, in file order.
#[derive(Default)]
struct SkinIndex {
    by_key: HashMap<SkinKey, Arc<Skin>>,
    variants: HashMap<Arc<str>, Vec<Arc<Skin>>>,
    rarity_by_category: HashMap<Arc<str>, Arc<Rarity>>,
    looks: IndexMap<Arc<str>, Look>,
    pools: HashMap<Arc<str>, Vec<OutcomePool>>,
}

impl SkinIndex {
    fn add(&mut self, skin: Skin) {
        let skin = Arc::new(skin);
        let variant_of = text(&skin.skin_id).filter(|_| !skin.is_souvenir);
        if let (Some(skin_id), true) = (
            variant_of,
            skin.paint == Paint::Unknown || skin.weapon_id.is_some(),
        ) {
            let variants = self.variants.entry(Arc::clone(skin_id)).or_default();
            variants.push(Arc::clone(&skin));
        }
        let (Some(weapon_id), false) = (skin.weapon_id, skin.paint == Paint::Unknown) else {
            return;
        };
        if let Some(wear) = skin.wear_name().and_then(wear_band) {
            let key = SkinKey {
                weapon_id,
                paint: skin.paint,
                is_stat_trak: skin.is_stat_trak,
                is_souvenir: skin.is_souvenir,
                wear,
            };
            self.by_key.insert(key, Arc::clone(&skin));
        }
        let category = skin
            .named
            .category
            .as_ref()
            .and_then(|tier| text(&tier.name));
        if let Some(hash) = text(&skin.named.market_hash_name) {
            let look = Look::new(&skin.named, category.cloned());
            self.looks.insert(Arc::clone(hash), look);
        }
        if let (Some(category), Some(rarity)) = (category, &skin.named.rarity)
            && category::STARRED.contains(&&**category)
        {
            let tier = self.rarity_by_category.entry(Arc::clone(category));
            tier.or_insert_with(|| Arc::clone(rarity));
        }
        if !skin.is_souvenir {
            self.add_outcome(&skin);
        }
    }

    /// The file has one record per wear; an outcome is the skin, not its wear.
    fn add_outcome(&mut self, skin: &Arc<Skin>) {
        for collection in &skin.collections {
            let pools = self.pools.entry(Arc::clone(&collection.id)).or_default();
            let place = pools
                .iter()
                .position(|pool| {
                    pool.is_stat_trak == skin.is_stat_trak && &*pool.rarity_id == skin.rarity_id()
                })
                .unwrap_or_else(|| {
                    pools.push(OutcomePool {
                        rarity_id: skin.rarity_id().into(),
                        is_stat_trak: skin.is_stat_trak,
                        skins: Vec::new(),
                    });
                    pools.len() - 1
                });
            let skins = &mut pools[place].skins;
            if !skins.iter().any(|other| other.skin_id == skin.skin_id) {
                skins.push(Arc::clone(skin));
            }
        }
    }
}

impl Catalog {
    pub(crate) fn build(mut files: CatalogFiles) -> Self {
        let collections = collections_by_skin(files.collections);
        let mut index = SkinIndex::default();
        for record in files.skins {
            let collections = record.skin_id.as_ref().and_then(|id| collections.get(id));
            let collections = collections.cloned().unwrap_or_default();
            index.add(Skin::new(record, collections));
        }
        let specials_by_skin = specials_by_skin(&mut files.crates);

        let crates = files.crates.into_iter().map(|record| record.named);
        let crates = share(crates.collect());
        let bases = share(files.bases);
        let keys = share(files.keys);
        let tools = share(files.tools);
        let agents = share(files.agents);
        let collectibles = share(files.collectibles);
        let stickers = share(files.stickers);
        let patches = share(files.patches);
        let keychains = share(files.keychains);
        let highlights = share(files.highlights);
        let music_kits = share(files.music_kits);

        let mut looks = index.looks;
        for (category, records) in [
            (category::CONTAINER, &crates),
            (category::KEY, &keys),
            (category::TOOL, &tools),
            (category::AGENT, &agents),
            (category::COLLECTIBLE, &collectibles),
            (category::STICKER, &stickers),
            (category::PATCH, &patches),
            (category::CHARM, &keychains),
            (category::HIGHLIGHT, &highlights),
            (category::MUSIC_KIT, &music_kits),
            (category::WEAPON, &bases),
        ] {
            for record in records {
                let Some(hash) = text(&record.market_hash_name) else {
                    continue;
                };
                // A record's own category wins, as when describing an item: vanilla knives say
                // "Knives", not "Weapon".
                let own = record.category.as_ref().and_then(|own| own.name.clone());
                looks
                    .entry(Arc::clone(hash))
                    .or_insert_with(|| Look::new(record, own.or_else(|| Some(category.into()))));
            }
        }

        let mut graffiti_by_kit: HashMap<u32, Vec<GraffitiRecord>> = HashMap::new();
        for record in files.graffiti {
            if let Some(kit) = record.named.def_index {
                graffiti_by_kit.entry(kit).or_default().push(record);
            }
        }

        Self {
            category_by_def: categories_by_def(&[
                (category::CONTAINER, &crates),
                (category::KEY, &keys),
                (category::AGENT, &agents),
                (category::COLLECTIBLE, &collectibles),
                (category::TOOL, &tools),
            ]),
            generic_by_def: by_def_index(
                [&bases, &crates, &keys, &tools, &agents, &collectibles]
                    .into_iter()
                    .flatten(),
            ),
            sticker_by_kit: by_def_index(&stickers),
            patch_by_kit: by_def_index(&patches),
            keychain_by_id: by_def_index(&keychains),
            highlight_by_id: by_def_index(&highlights),
            music_by_id: by_def_index(&music_kits),
            graffiti_by_kit,
            skin_by_key: index.by_key,
            variants_by_skin: index.variants,
            rarity_by_category: index.rarity_by_category,
            pools_by_collection: index.pools,
            specials_by_skin,
            looks,
        }
    }
}

#[cfg(test)]
impl Catalog {
    /// A catalog of these files, by file name; the others are empty.
    pub(crate) fn from_json(files: serde_json::Value) -> Self {
        fn read<T: serde::de::DeserializeOwned>(files: &serde_json::Value, name: &str) -> Vec<T> {
            let rows = files.get(name).cloned();
            rows.map_or_else(Vec::new, |rows| serde_json::from_value(rows).unwrap())
        }
        Self::build(CatalogFiles {
            skins: read(&files, file::SKINS),
            bases: read(&files, file::BASES),
            crates: read(&files, file::CRATES),
            keys: read(&files, file::KEYS),
            tools: read(&files, file::TOOLS),
            agents: read(&files, file::AGENTS),
            collectibles: read(&files, file::COLLECTIBLES),
            stickers: read(&files, file::STICKERS),
            patches: read(&files, file::PATCHES),
            graffiti: read(&files, file::GRAFFITI),
            keychains: read(&files, file::KEYCHAINS),
            highlights: read(&files, file::HIGHLIGHTS),
            music_kits: read(&files, file::MUSIC_KITS),
            collections: read(&files, file::COLLECTIONS),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_source_wins_a_shared_def_index_and_unlisted_ones_are_absent() {
        let records = |json: &str| share(serde_json::from_str(json).unwrap());
        let index = categories_by_def(&[
            (
                "Container",
                &records(r#"[{"name":"a","def_index":"10"},{"name":"b","def_index":11}]"#),
            ),
            (
                "Key",
                &records(r#"[{"name":"c","def_index":"10"},{"name":"d","def_index":"12"}]"#),
            ),
            (
                "Tool",
                &records(
                    r#"[{"name":"e","def_index":"12"},{"name":"f"},{"name":"g","def_index":"13"}]"#,
                ),
            ),
        ]);
        let mut found: Vec<_> = index.into_iter().collect();
        found.sort_unstable();
        assert_eq!(
            found,
            [
                (10, "Container"),
                (11, "Container"),
                (12, "Key"),
                (13, "Tool")
            ]
        );
    }
}
