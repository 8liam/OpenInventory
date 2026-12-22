//! The line under a sticker's or charm's name in its hover tooltip (`sticker-tooltip.ts` and
//! `charm-tooltip.ts`).

use super::types::CharmView;
use super::{charm_tooltip_config as charm_text, sticker_tooltip_config as sticker_text};
use crate::utils::format::format_money;

fn value_text(label: &str, price: Option<f64>, currency: Option<&str>) -> Option<String> {
    Some(format!("{label} {}", format_money(price?, currency?)))
}

/// A sticker's market value, when known.
pub fn sticker_tooltip_detail(price: Option<f64>, currency: Option<&str>) -> Option<String> {
    value_text(sticker_text::VALUE_LABEL, price, currency)
}

/// A charm's pattern seed and market value, when known.
pub fn charm_tooltip_detail(charm: &CharmView, currency: Option<&str>) -> Option<String> {
    let pattern = charm
        .pattern
        .map(|pattern| format!("{} #{pattern}", charm_text::PATTERN_LABEL));
    let value = value_text(charm_text::VALUE_LABEL, charm.price, currency);
    let parts: Vec<String> = pattern.into_iter().chain(value).collect();
    (!parts.is_empty()).then(|| parts.join(charm_text::SEPARATOR))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::test_items::charm;

    fn detail(pattern: Option<u32>, price: Option<f64>, currency: Option<&str>) -> Option<String> {
        let charm = CharmView {
            pattern,
            ..charm("Charm | Lil' Ava", price)
        };
        charm_tooltip_detail(&charm, currency)
    }

    #[test]
    fn a_charm_shows_its_pattern_then_its_value() {
        let usd = Some("USD");
        assert_eq!(detail(None, None, usd), None);
        assert_eq!(detail(Some(42), None, usd).as_deref(), Some("Pattern #42"));
        assert_eq!(
            detail(Some(7), Some(12.5), usd).as_deref(),
            Some("Pattern #7 · Value $12.50")
        );
        assert_eq!(detail(None, Some(3.0), usd).as_deref(), Some("Value $3.00"));
        assert_eq!(detail(None, Some(3.0), None), None);
    }

    #[test]
    fn a_sticker_shows_its_value_only_when_priced_in_a_known_currency() {
        assert_eq!(
            sticker_tooltip_detail(Some(412.5), Some("USD")).as_deref(),
            Some("Value $412.50")
        );
        assert_eq!(sticker_tooltip_detail(None, Some("USD")), None);
        assert_eq!(sticker_tooltip_detail(Some(3.0), None), None);
    }
}
