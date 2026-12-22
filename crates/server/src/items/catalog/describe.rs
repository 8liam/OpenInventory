//! Decodes a raw Game Coordinator item into what the app shows.

use std::borrow::Cow;
use std::sync::Arc;

use oi_core::items::types::{CharmView, ItemBase, StickerView, TerminalView};
use oi_core::storage::gc_config::{FINAL_OFFER_POINTS, SOUVENIR_QUALITY, gc_attribute, item_def};
use oi_steam::GcItem;

use super::config::{VANILLA_SKIN, category, name_prefix, terminal};
use super::records::{NamedRecord, Paint};
use super::skin::{Skin, wear_name_for};
use super::{Catalog, SkinKey, sized_image, wear_band};

const MS_PER_SECOND: i64 = 1_000;

#[derive(Clone, Debug)]
pub struct DescribedItem {
    pub view: ItemBase,
    pub skin: Option<Arc<Skin>>,
}

/// What an item turned out to be, before the parts all items share.
struct Match<'a> {
    record: Option<&'a NamedRecord>,
    category: &'a str,
    /// Set when the item is not called what its record is.
    name: Option<Cow<'a, str>>,
    market_hash_name: Option<Cow<'a, str>>,
    skin: Option<&'a Arc<Skin>>,
}

impl<'a> Match<'a> {
    fn new(category: &'a str, record: Option<&'a NamedRecord>) -> Self {
        Self {
            record,
            category,
            name: None,
            market_hash_name: None,
            skin: None,
        }
    }
}

fn named(record: Option<&Arc<NamedRecord>>) -> Option<&NamedRecord> {
    record.map(|record| &**record)
}

fn with_prefix<'a>(prefix: &str, name: &'a str) -> Cow<'a, str> {
    if name.starts_with(prefix) {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(format!("{prefix}{name}"))
    }
}

fn owned(text: &Option<Arc<str>>) -> Option<String> {
    text.as_deref().map(str::to_owned)
}

fn listing_name(record: &NamedRecord) -> Option<String> {
    let listed = record.market_hash_name.as_deref();
    Some(listed.unwrap_or(&record.name).to_owned())
}

impl Catalog {
    /// Decodes an item, in the order paint, kit, charm, music, definition index. `now_ms` decides
    /// whether a trade hold is still running.
    pub fn describe(&self, item: &GcItem, now_ms: i64) -> DescribedItem {
        let mut found = self.identify(item);
        self.fall_back_to_def_index(item, &mut found);
        let terminal = read_terminal(item, &mut found);

        let Match { record, skin, .. } = found;
        let rarity = record
            .and_then(|record| record.rarity.as_ref())
            .or_else(|| self.rarity_by_category.get(found.category));
        let is_painted = item.paint_index.is_some();
        let is_souvenir_charm = found.category == category::SOUVENIR_CHARM;
        let market_hash_name = found
            .market_hash_name
            .or_else(|| found.name.clone())
            .map(Cow::into_owned)
            .or_else(|| record.and_then(listing_name));
        let name = match (found.name, record) {
            (Some(name), _) => name.into_owned(),
            (None, Some(record)) => (*record.name).to_owned(),
            (None, None) => format!("Item #{}", item.def_index),
        };
        let held_until = item.tradable_after.map(|until| until.0 * MS_PER_SECOND);
        let view = ItemBase {
            id: item.id.to_string(),
            name,
            market_hash_name,
            image_url: sized_image(record.and_then(|record| record.image.as_deref())),
            rarity_color: rarity.and_then(|rarity| owned(&rarity.color)),
            rarity_name: rarity.and_then(|rarity| owned(&rarity.name)),
            category: found.category.to_owned(),
            custom_name: item.custom_name.clone(),
            wear: item.paint_wear,
            paint_seed: item.paint_seed,
            paint_index: item.paint_index,
            min_wear: skin.and_then(|skin| skin.min_float),
            max_wear: skin.and_then(|skin| skin.max_float),
            wear_name: item.paint_wear.map(|wear| wear_name_for(wear).to_owned()),
            is_stat_trak: is_stat_trak(item),
            is_souvenir: is_souvenir(item),
            stickers: if is_painted {
                self.sticker_views(item)
            } else {
                Vec::new()
            },
            charms: if is_painted {
                self.charm_views(item)
            } else {
                Vec::new()
            },
            pattern: (item.def_index == item_def::CHARM)
                .then(|| item.attribute_u32(gc_attribute::KEYCHAIN_PATTERN))
                .flatten(),
            terminal,
            video_url: record
                .filter(|_| is_souvenir_charm)
                .and_then(|record| owned(&record.video)),
            tradable_after: held_until.filter(|until| *until > now_ms),
        };
        DescribedItem {
            view,
            skin: skin.cloned(),
        }
    }

    fn identify(&self, item: &GcItem) -> Match<'_> {
        if let (Some(paint), Some(wear)) = (item.paint_index, item.paint_wear) {
            return self.find_skin(item, paint, wear);
        }
        let kit = item.stickers.as_ref().and_then(|stickers| stickers.first());
        let kit = kit.map(|sticker| sticker.sticker_id);
        match (item.def_index, kit) {
            (item_def::STICKER, Some(kit)) => {
                Match::new(category::STICKER, named(self.sticker_by_kit.get(&kit)))
            }
            (item_def::PATCH, Some(kit)) => {
                Match::new(category::PATCH, named(self.patch_by_kit.get(&kit)))
            }
            (item_def::SEALED_GRAFFITI | item_def::GRAFFITI, Some(kit)) => {
                let tint = item.attribute_u32(gc_attribute::SPRAY_TINT_ID);
                let options = self
                    .graffiti_by_kit
                    .get(&kit)
                    .map_or(&[][..], Vec::as_slice);
                let exact = options.iter().find(|option| option.has_tint(tint));
                let record = exact.or(options.first()).map(|option| &option.named);
                Match::new(category::GRAFFITI, record)
            }
            (item_def::CHARM, _) => self.find_charm(item),
            (item_def::MUSIC_KIT, _) => {
                let kit = item.attribute_u32(gc_attribute::MUSIC_ID);
                let record = kit.and_then(|kit| self.music_by_id.get(&kit));
                Match::new(category::MUSIC_KIT, named(record))
            }
            _ => Match::new(category::UNKNOWN, None),
        }
    }

    fn find_skin(&self, item: &GcItem, paint: u32, wear: f64) -> Match<'_> {
        let with_flags = |is_stat_trak, is_souvenir| {
            self.skin_by_key.get(&SkinKey {
                weapon_id: item.def_index,
                paint: Paint::Kit(paint),
                is_stat_trak,
                is_souvenir,
                wear: wear_band(wear_name_for(wear))?,
            })
        };
        let skin = with_flags(is_stat_trak(item), is_souvenir(item));
        let Some(skin) = skin.or_else(|| with_flags(false, false)) else {
            return Match::new(category::UNKNOWN, None);
        };
        let own = skin.named.category.as_ref();
        let category = own.and_then(|own| own.name.as_deref());
        Match {
            skin: Some(skin),
            ..Match::new(category.unwrap_or(category::SKIN), Some(&skin.named))
        }
    }

    /// A charm that is not attached to anything.
    fn find_charm(&self, item: &GcItem) -> Match<'_> {
        if let Some(sticker) = item.attribute_u32(gc_attribute::KEYCHAIN_STICKER) {
            let record = named(self.sticker_by_kit.get(&sticker));
            return Match {
                name: record.map(|record| {
                    let name = &record.name;
                    Cow::Owned(name.replacen(name_prefix::STICKER, name_prefix::SLAB, 1))
                }),
                ..Match::new(category::STICKER_SLAB, record)
            };
        }
        if let Some(highlight) = item.attribute_u32(gc_attribute::KEYCHAIN_HIGHLIGHT) {
            let record = named(self.highlight_by_id.get(&highlight));
            return Match {
                // The highlights data may already carry the prefix.
                name: record.map(|record| with_prefix(name_prefix::SOUVENIR_CHARM, &record.name)),
                ..Match::new(category::SOUVENIR_CHARM, record)
            };
        }
        match item.attribute_u32(gc_attribute::KEYCHAIN_ID) {
            Some(charm) => Match::new(category::CHARM, named(self.keychain_by_id.get(&charm))),
            None => Match::new(category::UNKNOWN, None),
        }
    }

    fn fall_back_to_def_index<'a>(&'a self, item: &GcItem, found: &mut Match<'a>) {
        if found.record.is_some() {
            return;
        }
        let Some(record) = named(self.generic_by_def.get(&item.def_index)) else {
            return;
        };
        found.record = Some(record);
        if found.category != category::UNKNOWN {
            return;
        }
        let own = record.category.as_ref().and_then(|own| own.name.as_deref());
        found.category = own.unwrap_or_else(|| {
            let listed = self.category_by_def.get(&item.def_index);
            listed.copied().unwrap_or(category::WEAPON)
        });
        if category::STARRED.contains(&found.category) {
            let starred = with_prefix(name_prefix::STAR, &record.name);
            found.name = Some(Cow::Owned(format!("{starred} | {VANILLA_SKIN}")));
            found.market_hash_name = Some(starred);
        }
    }

    fn sticker_views(&self, item: &GcItem) -> Vec<StickerView> {
        let stickers = item.stickers.iter().flatten();
        stickers
            .filter_map(|sticker| self.sticker_by_kit.get(&sticker.sticker_id))
            .map(|record| StickerView {
                name: (*record.name).to_owned(),
                image_url: sized_image(record.image.as_deref()),
                market_hash_name: listing_name(record),
                price: None,
            })
            .collect()
    }

    /// The charm attached to a weapon: souvenir highlight charms use the highlight attribute.
    fn charm_views(&self, item: &GcItem) -> Vec<CharmView> {
        let highlight = item.attribute_u32(gc_attribute::KEYCHAIN_HIGHLIGHT);
        let record = match highlight {
            Some(highlight) => self.highlight_by_id.get(&highlight),
            None => item
                .attribute_u32(gc_attribute::KEYCHAIN_ID)
                .and_then(|charm| self.keychain_by_id.get(&charm)),
        };
        let charm = record.map(|record| CharmView {
            name: (*record.name).to_owned(),
            image_url: sized_image(record.image.as_deref()),
            pattern: item.attribute_u32(gc_attribute::KEYCHAIN_PATTERN),
            video_url: highlight.and_then(|_| owned(&record.video)),
            market_hash_name: listing_name(record),
            price: None,
        });
        charm.into_iter().collect()
    }
}

fn is_stat_trak(item: &GcItem) -> bool {
    item.attribute
        .iter()
        .any(|attribute| attribute.def_index == Some(gc_attribute::KILL_EATER))
}

fn is_souvenir(item: &GcItem) -> bool {
    item.quality == Some(SOUVENIR_QUALITY)
}

fn read_terminal(item: &GcItem, found: &mut Match<'_>) -> Option<TerminalView> {
    let record = found.record?;
    if found.category != category::CONTAINER || !record.name.contains(terminal::MARKER) {
        return None;
    }
    let expiry = item.attribute_u32(gc_attribute::EXPIRATION_DATE);
    if expiry.is_some() {
        // Activating a Terminal keeps its def_index; only the listing name changes.
        let active = record.name.replacen(terminal::SEALED, terminal::ACTIVE, 1);
        found.name = Some(Cow::Owned(active.clone()));
        found.market_hash_name = Some(Cow::Owned(active));
    }
    Some(TerminalView {
        is_active: expiry.is_some(),
        expires_at: expiry.map(|expiry| i64::from(expiry) * MS_PER_SECOND),
        is_final_offer: item.attribute_u32(gc_attribute::QUEST_POINTS_REMAINING)
            == Some(FINAL_OFFER_POINTS),
    })
}
