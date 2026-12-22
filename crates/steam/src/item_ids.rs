use oi_core::storage::gc_config::placeholder_item_id::{SHIFT_BITS, TOP_NIBBLE};

use crate::ItemId;

/// True for the GC's placeholder entries; never real, ownable assets.
#[must_use]
pub fn is_placeholder(id: ItemId) -> bool {
    id.0 >> SHIFT_BITS == TOP_NIBBLE
}

/// The same for an id as text.
/// Ids that are not numbers are left for the caller to handle as normal items.
#[must_use]
pub fn is_placeholder_item_id(id: &str) -> bool {
    id.parse().is_ok_and(is_placeholder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_the_placeholder_ids_seen_on_a_real_account() {
        assert!(is_placeholder_item_id("17293822569102708641")); // CS:GO Weapon Case
        assert!(is_placeholder_item_id("17293822569110896676")); // P250
    }

    #[test]
    fn flags_the_whole_range_not_just_known_ids() {
        assert!(is_placeholder_item_id("18446744073709551615")); // 0xFFFF…
        assert!(is_placeholder_item_id("17293822569102708642"));
    }

    #[test]
    fn keeps_real_asset_ids() {
        assert!(!is_placeholder_item_id("30355550178")); // a real storage unit
        assert!(!is_placeholder_item_id("1"));
        assert!(!is_placeholder_item_id("172938225691027086"));
    }

    #[test]
    fn does_not_flag_non_numeric_ids() {
        assert!(!is_placeholder_item_id("not-a-number"));
        assert!(!is_placeholder_item_id(""));
    }
}
