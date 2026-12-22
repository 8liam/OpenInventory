use crate::ItemId;
use crate::protobuf::push_varint;

/// Protobuf field tags of CMsgOpenCrate: (field number << 3) | wire type.
const TAG_TOOL_ITEM_ID: u8 = 0x08;
const TAG_SUBJECT_ITEM_ID: u8 = 0x10;
const TAG_POINTS_REMAINING: u8 = 0x20;

fn push_field(bytes: &mut Vec<u8>, tag: u8, value: u64) {
    bytes.push(tag);
    push_varint(bytes, value);
}

/// CMsgOpenCrate (k_EMsgGCOpenCrate) with the Terminal as both tool and subject: asks
/// for an offer. With 0 points it generates the first offer of a freshly activated
/// Terminal; with the Terminal's current points it moves on to the next offer, which
/// can't be undone. points_remaining is always written, as the game does.
#[must_use]
pub fn encode_request_offer(item_id: ItemId, points_remaining: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_field(&mut bytes, TAG_TOOL_ITEM_ID, item_id.0);
    push_field(&mut bytes, TAG_SUBJECT_ITEM_ID, item_id.0);
    push_field(&mut bytes, TAG_POINTS_REMAINING, points_remaining.into());
    bytes
}

/// CMsgOpenCrate sent as k_EMsgGCVolatileItemLoadContents: asks the GC to load the
/// offer an active Terminal currently presents. Read-only; nothing is bought.
#[must_use]
pub fn encode_load_terminal_offer(item_id: ItemId, points_remaining: u32) -> Vec<u8> {
    let mut bytes = encode_open_crate(item_id);
    if points_remaining > 0 {
        push_field(&mut bytes, TAG_POINTS_REMAINING, points_remaining.into());
    }
    bytes
}

/// CMsgOpenCrate (k_EMsgGCOpenCrate) for a Terminal. tool_item_id stays unset,
/// because a Terminal needs no key.
#[must_use]
pub fn encode_open_crate(item_id: ItemId) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_field(&mut bytes, TAG_SUBJECT_ITEM_ID, item_id.0);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_only_the_subject_item_id() {
        assert_eq!(encode_open_crate(ItemId(300)), [0x10, 0xac, 0x02]);
    }

    #[test]
    fn encodes_ids_above_2_53_without_losing_precision() {
        assert_eq!(
            encode_open_crate(ItemId(18_446_744_073_709_551_615)),
            [
                0x10, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01
            ]
        );
    }

    #[test]
    fn load_offer_adds_points_only_when_there_are_some() {
        assert_eq!(
            encode_load_terminal_offer(ItemId(300), 0),
            [0x10, 0xac, 0x02]
        );
        assert_eq!(
            encode_load_terminal_offer(ItemId(300), 300),
            [0x10, 0xac, 0x02, 0x20, 0xac, 0x02]
        );
    }

    #[test]
    fn offer_request_names_the_terminal_twice_and_always_sends_points() {
        assert_eq!(
            encode_request_offer(ItemId(300), 0),
            [0x08, 0xac, 0x02, 0x10, 0xac, 0x02, 0x20, 0x00]
        );
        assert_eq!(
            encode_request_offer(ItemId(300), 1),
            [0x08, 0xac, 0x02, 0x10, 0xac, 0x02, 0x20, 0x01]
        );
    }
}
