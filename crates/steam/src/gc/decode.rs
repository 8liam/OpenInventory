//! Turns the GC's CSOEconItem into a [`GcItem`], reading its attributes the way globaloffensive does.

use steam_vent_proto_common::protobuf::{self, Message};
use steam_vent_proto_csgo::base_gcmessages::CSOEconItem;

use super::config::{DEF_INDEX_STORAGE_UNIT, STICKER_SLOTS, attribute as attr};
use super::item::{GcAttribute, GcEquipped, GcItem, GcSticker, GcTime, ItemId, ValueBytes};

#[derive(Debug, thiserror::Error)]
pub(super) enum ItemError {
    #[error("not a CSOEconItem")]
    Protobuf(#[from] protobuf::Error),
    #[error("the item has no id or definition")]
    Unidentified,
}

/// Set in `inventory` on items the player has not acknowledged yet, which have no position.
const NEW_ITEM_BIT: u32 = 1 << 30;
const POSITION_MASK: u32 = 0xffff;
/// The tag and length in front of the text of a string attribute.
const TEXT_PREFIX: usize = 2;

pub(super) fn decode_id(bytes: &[u8]) -> Result<ItemId, ItemError> {
    let id = CSOEconItem::parse_from_bytes(bytes)?
        .id
        .ok_or(ItemError::Unidentified)?;
    Ok(ItemId(id))
}

pub(super) fn decode_item(bytes: &[u8]) -> Result<GcItem, ItemError> {
    let item = plain_item(CSOEconItem::parse_from_bytes(bytes)?).ok_or(ItemError::Unidentified)?;
    Ok(with_derived_fields(item))
}

/// The fields Steam sends, unchanged.
fn plain_item(item: CSOEconItem) -> Option<GcItem> {
    let attribute = item.attribute.into_iter().map(|entry| GcAttribute {
        def_index: entry.def_index,
        value: entry.value,
        value_bytes: entry.value_bytes.map(ValueBytes),
    });
    let equipped_state = item.equipped_state.into_iter().map(|entry| GcEquipped {
        new_class: entry.new_class,
        new_slot: entry.new_slot,
    });
    Some(GcItem {
        attribute: attribute.collect(),
        equipped_state: equipped_state.collect(),
        id: ItemId(item.id?),
        account_id: item.account_id,
        inventory: item.inventory,
        def_index: item.def_index?,
        quantity: item.quantity,
        level: item.level,
        quality: item.quality,
        flags: item.flags,
        origin: item.origin,
        custom_name: item.custom_name,
        custom_desc: item.custom_desc,
        interior_item: item
            .interior_item
            .0
            .and_then(|inner| plain_item(*inner))
            .map(Box::new),
        in_use: item.in_use,
        style: item.style,
        original_id: item.original_id.map(ItemId),
        rarity: item.rarity,
        position: None,
        casket_id: None,
        paint_index: None,
        paint_seed: None,
        paint_wear: None,
        tradable_after: None,
        kill_eater_value: None,
        kill_eater_score_type: None,
        quest_id: None,
        stickers: None,
        casket_contained_item_count: None,
    })
}

fn with_derived_fields(item: GcItem) -> GcItem {
    let integer = |def_index| item.attribute_u32(def_index);
    let float = |def_index| integer(def_index).map(|bits| f64::from(f32::from_bits(bits)));
    let packed = item.inventory.unwrap_or(0);
    let casket_id = integer(attr::CASKET_ID_LOW)
        .zip(integer(attr::CASKET_ID_HIGH))
        .map(|(low, high)| ItemId(u64::from(high) << 32 | u64::from(low)));
    let stickers: Vec<GcSticker> = (0..STICKER_SLOTS)
        .filter_map(|slot| sticker(&item, slot))
        .collect();
    GcItem {
        position: Some(if packed & NEW_ITEM_BIT == 0 {
            packed & POSITION_MASK
        } else {
            0
        }),
        casket_id,
        custom_name: item
            .custom_name
            .clone()
            .filter(|name| !name.is_empty())
            .or_else(|| {
                let text = item
                    .attribute_bytes(attr::CUSTOM_NAME)?
                    .get(TEXT_PREFIX..)?;
                Some(String::from_utf8_lossy(text).into_owned())
            }),
        // These two are whole numbers that the GC stores as floats.
        paint_index: float(attr::PAINT_INDEX).map(|value| value as u32),
        paint_seed: float(attr::PAINT_SEED).map(|value| value as u32),
        paint_wear: float(attr::PAINT_WEAR),
        tradable_after: integer(attr::TRADABLE_AFTER).map(|seconds| GcTime(seconds.into())),
        kill_eater_value: integer(attr::KILL_EATER),
        kill_eater_score_type: integer(attr::KILL_EATER_SCORE_TYPE),
        quest_id: integer(attr::QUEST_ID),
        stickers: Some(stickers).filter(|stickers| !stickers.is_empty()),
        casket_contained_item_count: (item.def_index == DEF_INDEX_STORAGE_UNIT)
            .then(|| integer(attr::CASKET_ITEM_COUNT).unwrap_or(0)),
        ..item
    }
}

/// The sticker (or patch) whose attributes are the `slot`-th group.
fn sticker(item: &GcItem, slot: u32) -> Option<GcSticker> {
    let float = |def_index| {
        item.attribute_u32(def_index)
            .map(|bits| f32::from_bits(bits).into())
    };
    let first = attr::STICKER_FIRST + slot * 4;
    let offset = attr::STICKER_OFFSET_FIRST + slot * 2;
    Some(GcSticker {
        sticker_id: item.attribute_u32(first)?,
        // Since the 2024-02-06 update this attribute, when set, says which slot the sticker is
        // in, rather than the slot the other attributes are numbered by.
        slot: item
            .attribute_u32(attr::STICKER_SCHEMA_FIRST + slot)
            .unwrap_or(slot),
        wear: float(first + 1),
        scale: float(first + 2),
        rotation: float(first + 3),
        offset_x: float(offset),
        offset_y: float(offset + 1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{from_hex, golden};
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Sample {
        name: String,
        hex: String,
        json: String,
    }

    fn samples() -> Vec<Sample> {
        golden(include_str!("../../../../fixtures/golden/steam/items.json"))
    }

    #[test]
    fn items_are_stored_exactly_as_the_node_app_stores_them() {
        for sample in samples() {
            let item = decode_item(&from_hex(&sample.hex)).unwrap();
            assert_eq!(
                serde_json::to_string(&item).unwrap(),
                sample.json,
                "{}",
                sample.name
            );
        }
    }

    #[test]
    fn stored_items_load_back() {
        for sample in samples() {
            let stored: GcItem = serde_json::from_str(&sample.json).unwrap();
            assert_eq!(
                stored,
                decode_item(&from_hex(&sample.hex)).unwrap(),
                "{}",
                sample.name
            );
        }
    }

    #[test]
    fn items_from_other_versions_load() {
        let stored: GcItem = serde_json::from_str(
            r#"{"id":"30355550001","def_index":7,"added_later":{"a":[1]},"paint_wear":0}"#,
        )
        .unwrap();
        assert_eq!(stored.id, ItemId(30_355_550_001));
        assert_eq!((stored.paint_wear, stored.casket_id), (Some(0.0), None));
    }

    #[test]
    fn attributes_too_short_to_read_are_ignored() {
        let mut item = CSOEconItem {
            id: Some(1),
            def_index: Some(7),
            ..Default::default()
        };
        for def_index in [attr::PAINT_INDEX, attr::CUSTOM_NAME, attr::STICKER_FIRST] {
            item.attribute.push(
                steam_vent_proto_csgo::base_gcmessages::CSOEconItemAttribute {
                    def_index: Some(def_index),
                    value_bytes: Some(vec![1]),
                    ..Default::default()
                },
            );
        }
        let decoded = decode_item(&item.write_to_bytes().unwrap()).unwrap();
        assert_eq!(decoded.paint_index, None);
        assert_eq!(decoded.custom_name, None);
        assert_eq!(decoded.stickers, None);
    }
}
