//! What the stickers and charms on a weapon are worth (`sticker-value.ts` and `charm-value.ts`).

use super::types::ItemView;

/// Combined market value of the stickers applied to a weapon, or `None` when none is priced.
pub fn applied_stickers_value(item: &ItemView) -> Option<f64> {
    let stickers = item.stickers.iter();
    sum_attached(
        item,
        stickers.map(|sticker| (&sticker.market_hash_name, sticker.price)),
    )
}

/// Combined market value of the charms attached to a weapon, or `None` when none is priced.
pub fn attached_charms_value(item: &ItemView) -> Option<f64> {
    let charms = item.charms.iter();
    sum_attached(
        item,
        charms.map(|charm| (&charm.market_hash_name, charm.price)),
    )
}

/// A loose sticker or charm lists itself as attached, and its own price already covers it, so it
/// is skipped.
fn sum_attached<'a>(
    item: &ItemView,
    attached: impl Iterator<Item = (&'a Option<String>, Option<f64>)>,
) -> Option<f64> {
    attached
        .filter(|(market_hash_name, _)| **market_hash_name != item.market_hash_name)
        .filter_map(|(_, price)| price)
        .fold(None, |total, price| Some(total.unwrap_or(0.0) + price))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::test_items::{charm, item, sticker};

    fn named(market_hash_name: &str) -> ItemView {
        ItemView {
            market_hash_name: Some(market_hash_name.to_owned()),
            ..item()
        }
    }

    #[test]
    fn nothing_attached_or_nothing_priced_has_no_value() {
        assert_eq!(applied_stickers_value(&item()), None);
        assert_eq!(attached_charms_value(&item()), None);
        let unpriced = ItemView {
            stickers: vec![sticker("S", None)],
            charms: vec![charm("C", None)],
            ..item()
        };
        assert_eq!(applied_stickers_value(&unpriced), None);
        assert_eq!(attached_charms_value(&unpriced), None);
    }

    #[test]
    fn sums_the_priced_ones_and_ignores_the_rest() {
        let weapon = ItemView {
            stickers: vec![
                sticker("A", Some(10.0)),
                sticker("B", Some(2.5)),
                sticker("C", None),
            ],
            charms: vec![
                charm("Charm | Lil' Ava", Some(12.5)),
                charm("Charm | Lil' Ava", None),
                charm("Charm | Lil' Ava", Some(3.0)),
            ],
            ..item()
        };
        assert_eq!(applied_stickers_value(&weapon), Some(12.5));
        assert_eq!(attached_charms_value(&weapon), Some(15.5));
    }

    #[test]
    fn skips_a_loose_sticker_or_charm_that_lists_itself() {
        let loose_sticker = ItemView {
            stickers: vec![sticker("S", Some(5.0))],
            ..named("S")
        };
        assert_eq!(applied_stickers_value(&loose_sticker), None);
        let loose_charm = ItemView {
            charms: vec![charm("Charm | Lil' Ava", Some(9.0))],
            ..named("Charm | Lil' Ava")
        };
        assert_eq!(attached_charms_value(&loose_charm), None);
    }
}
