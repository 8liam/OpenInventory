//! CS2 "masked" inspect links: a CEconItemPreviewDataBlock in hex, built from the item's own Game
//! Coordinator data, so it needs no Steam round trip.

use flate2::Crc;
use oi_core::storage::gc_config::gc_attribute;
use oi_steam::GcItem;

/// Prefix of the `steam://` URL; the encoded hex follows it.
const URL_PREFIX: &str = "steam://run/730//+csgo_econ_action_preview%20";
/// The masked payload starts with this version byte.
const VERSION_BYTE: u8 = 0;
/// SteamID64 of account id 0; subtract it to get the 32-bit account id.
const STEAM_ID_64_BASE: u64 = 76_561_197_960_265_728;
/// Slot a charm occupies in the keychain list.
const CHARM_SLOT: u32 = 0;
/// The part of the checksum's CRC that is not multiplied.
const CHECKSUM_CRC_MASK: u32 = 0xffff;

/// Field numbers of CEconItemPreviewDataBlock.
mod preview_field {
    pub const ACCOUNT_ID: u8 = 1;
    pub const ITEM_ID: u8 = 2;
    pub const DEF_INDEX: u8 = 3;
    pub const PAINT_INDEX: u8 = 4;
    pub const RARITY: u8 = 5;
    pub const QUALITY: u8 = 6;
    pub const PAINT_WEAR: u8 = 7;
    pub const PAINT_SEED: u8 = 8;
    pub const KILL_EATER_SCORE_TYPE: u8 = 9;
    pub const KILL_EATER_VALUE: u8 = 10;
    pub const CUSTOM_NAME: u8 = 11;
    pub const STICKERS: u8 = 12;
    pub const KEYCHAINS: u8 = 20;
}

/// Field numbers of its nested Sticker message.
mod sticker_field {
    pub const SLOT: u8 = 1;
    pub const STICKER_ID: u8 = 2;
    pub const WEAR: u8 = 3;
    pub const SCALE: u8 = 4;
    pub const ROTATION: u8 = 5;
    pub const OFFSET_X: u8 = 7;
    pub const OFFSET_Y: u8 = 8;
    pub const PATTERN: u8 = 10;
}

mod wire_type {
    pub const VARINT: u8 = 0;
    pub const LENGTH_DELIMITED: u8 = 2;
    pub const FIXED_32: u8 = 5;
}

const VARINT_BITS: u32 = 7;
const VARINT_MORE: u8 = 0x80;

/// A protobuf message being written.
#[derive(Default)]
struct Message(Vec<u8>);

impl Message {
    fn raw_varint(&mut self, mut value: u64) {
        while value >= u64::from(VARINT_MORE) {
            self.0.push(value.to_le_bytes()[0] | VARINT_MORE);
            value >>= VARINT_BITS;
        }
        self.0.push(value.to_le_bytes()[0]);
    }

    fn tag(&mut self, field: u8, wire_type: u8) {
        self.raw_varint(u64::from(field) << 3 | u64::from(wire_type));
    }

    fn varint(&mut self, field: u8, value: impl Into<u64>) {
        self.tag(field, wire_type::VARINT);
        self.raw_varint(value.into());
    }

    fn optional(&mut self, field: u8, value: Option<u32>) {
        if let Some(value) = value {
            self.varint(field, value);
        }
    }

    fn float(&mut self, field: u8, value: Option<f64>) {
        if let Some(value) = value {
            self.tag(field, wire_type::FIXED_32);
            self.0.extend((value as f32).to_le_bytes());
        }
    }

    fn bytes(&mut self, field: u8, value: &[u8]) {
        self.tag(field, wire_type::LENGTH_DELIMITED);
        self.raw_varint(value.len() as u64);
        self.0.extend(value);
    }
}

fn charm_message(item: &GcItem) -> Option<Message> {
    let charm = item.attribute_u32(gc_attribute::KEYCHAIN_ID)?;
    let mut message = Message::default();
    message.varint(sticker_field::SLOT, CHARM_SLOT);
    message.varint(sticker_field::STICKER_ID, charm);
    let pattern = item.attribute_u32(gc_attribute::KEYCHAIN_PATTERN);
    message.optional(sticker_field::PATTERN, pattern);
    Some(message)
}

/// Wraps the encoded block the way the game expects: version byte first, checksum last.
fn mask(payload: &[u8]) -> String {
    let mut block = vec![VERSION_BYTE];
    block.extend(payload);
    let mut crc = Crc::new();
    crc.update(&block);
    let crc = crc.sum();
    // The game keeps the low 32 bits of length * crc.
    let product = (payload.len() as u64).wrapping_mul(u64::from(crc)) as u32;
    let checksum = (crc & CHECKSUM_CRC_MASK) ^ product;
    block.extend(checksum.to_be_bytes());
    block.iter().map(|byte| format!("{byte:02X}")).collect()
}

/// Opens the item in CS2's inspect screen. `None` for items with no paint (nothing for the screen
/// to show).
pub(crate) fn build_inspect_link(item: &GcItem, steam_id: &str) -> Option<String> {
    let paint_index = item.paint_index?;
    let account_id = steam_id
        .parse::<u64>()
        .ok()?
        .checked_sub(STEAM_ID_64_BASE)?;
    let mut block = Message::default();
    block.varint(preview_field::ACCOUNT_ID, account_id);
    block.varint(preview_field::ITEM_ID, item.id.0);
    block.varint(preview_field::DEF_INDEX, item.def_index);
    block.varint(preview_field::PAINT_INDEX, paint_index);
    block.optional(preview_field::RARITY, item.rarity);
    block.optional(preview_field::QUALITY, item.quality);
    // The wear is a float on the item but travels as its raw 32-bit pattern.
    let wear_bits = item.paint_wear.map(|wear| (wear as f32).to_bits());
    block.optional(preview_field::PAINT_WEAR, wear_bits);
    block.optional(preview_field::PAINT_SEED, item.paint_seed);
    block.optional(
        preview_field::KILL_EATER_SCORE_TYPE,
        item.kill_eater_score_type,
    );
    block.optional(preview_field::KILL_EATER_VALUE, item.kill_eater_value);
    if let Some(name) = &item.custom_name {
        block.bytes(preview_field::CUSTOM_NAME, name.as_bytes());
    }
    for sticker in item.stickers.iter().flatten() {
        let mut message = Message::default();
        message.varint(sticker_field::SLOT, sticker.slot);
        message.varint(sticker_field::STICKER_ID, sticker.sticker_id);
        message.float(sticker_field::WEAR, sticker.wear);
        message.float(sticker_field::SCALE, sticker.scale);
        message.float(sticker_field::ROTATION, sticker.rotation);
        message.float(sticker_field::OFFSET_X, sticker.offset_x);
        message.float(sticker_field::OFFSET_Y, sticker.offset_y);
        block.bytes(preview_field::STICKERS, &message.0);
    }
    if let Some(charm) = charm_message(item) {
        block.bytes(preview_field::KEYCHAINS, &charm.0);
    }
    Some(format!("{URL_PREFIX}{}", mask(&block.0)))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::test_support::gc_item;

    const STEAM_ID: &str = "76561198000000000";

    #[test]
    fn items_without_paint_and_ids_that_are_no_account_have_no_link() {
        let bare = gc_item(json!({"id": "1", "def_index": 7}));
        assert_eq!(build_inspect_link(&bare, STEAM_ID), None);
        let painted = gc_item(json!({"id": "1", "def_index": 7, "paint_index": 282}));
        assert!(build_inspect_link(&painted, STEAM_ID).is_some());
        for steam_id in ["1", "", "76561197960265727"] {
            assert_eq!(build_inspect_link(&painted, steam_id), None, "{steam_id}");
        }
    }
}
