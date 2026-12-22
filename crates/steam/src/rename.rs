use crate::ItemId;
use crate::protobuf::push_varint;

/// Protobuf field tags of CMsgModifyItemStringAttr: (field number << 3) | wire type.
const TAG_SUBJECT_ITEM_ID: u8 = 0x10;
const TAG_ATTR_VALUE: u8 = 0x22;

/// CMsgModifyItemStringAttr naming a storage unit (k_EMsgGCNameItem).
/// tool_item_id stays unset, because units need no name tag.
#[must_use]
pub fn encode_name_item(item_id: ItemId, name: &str) -> Vec<u8> {
    let mut bytes = vec![TAG_SUBJECT_ITEM_ID];
    push_varint(&mut bytes, item_id.0);
    bytes.push(TAG_ATTR_VALUE);
    push_varint(&mut bytes, name.len() as u64);
    bytes.extend_from_slice(name.as_bytes());
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_subject_item_id_and_name() {
        assert_eq!(
            encode_name_item(ItemId(300), "Vault"),
            [&[0x10, 0xac, 0x02, 0x22, 5], "Vault".as_bytes()].concat()
        );
    }

    #[test]
    fn encodes_ids_above_2_53_without_losing_precision() {
        let encoded = encode_name_item(ItemId(18_446_744_073_709_551_615), "x");
        assert_eq!(
            encoded[..11],
            [
                0x10, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01
            ]
        );
    }

    #[test]
    fn encodes_multi_byte_names_by_byte_length() {
        assert_eq!(
            encode_name_item(ItemId(1), "é"),
            [0x10, 1, 0x22, 2, 0xc3, 0xa9]
        );
    }
}
