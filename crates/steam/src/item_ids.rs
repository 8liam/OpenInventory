// The GC lists placeholder ("default") items whose ids have the top four bits set
// (0xF000…), with the def index in the low bits. Real assets have small ids.
const PLACEHOLDER_SHIFT_BITS: u32 = 60;
const PLACEHOLDER_TOP_NIBBLE: u64 = 0xf;

/// True for the GC's placeholder entries; never real, ownable assets.
/// Ids that are not numbers are left for the caller to handle as normal items.
#[must_use]
pub fn is_placeholder_item_id(id: &str) -> bool {
    id.parse::<u64>()
        .is_ok_and(|id| id >> PLACEHOLDER_SHIFT_BITS == PLACEHOLDER_TOP_NIBBLE)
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
