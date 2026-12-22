use super::float_bar::on_scale;
use super::types::ItemView;

/// True when the item has a finite float, a paint seed, stickers or charms: something the card can
/// show.
pub fn can_inspect(item: &ItemView) -> bool {
    on_scale(item.wear).is_some()
        || item.paint_seed.is_some()
        || !item.stickers.is_empty()
        || !item.charms.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::test_items::{charm, item, sticker};

    fn with_float(wear: f64, paint_seed: Option<u32>) -> bool {
        can_inspect(&ItemView {
            wear: Some(wear),
            paint_seed,
            ..item()
        })
    }

    #[test]
    fn items_with_nothing_to_show_like_cases_cannot_be_inspected() {
        assert!(!can_inspect(&item()));
    }

    #[test]
    fn a_float_counts_including_zero_but_not_when_it_is_not_a_number() {
        assert!(with_float(0.12, None));
        assert!(with_float(0.0, None));
        assert!(!with_float(f64::NAN, None));
        assert!(!with_float(f64::INFINITY, None));
        assert!(with_float(f64::NAN, Some(5)));
    }

    #[test]
    fn a_paint_seed_stickers_or_charms_count() {
        let seeded = ItemView {
            paint_seed: Some(0),
            ..item()
        };
        let stickered = ItemView {
            stickers: vec![sticker("Sticker | Crown", None)],
            ..item()
        };
        let charmed = ItemView {
            charms: vec![charm("Charm", None)],
            ..item()
        };
        assert!([seeded, stickered, charmed].iter().all(can_inspect));
    }
}
