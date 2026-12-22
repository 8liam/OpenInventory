use super::attachments::is_notable;
use super::attachments::types::AttachmentKind;
use super::highlights_config::{CRAFT_LABEL, FLOAT_LABEL_PREFIX, SEED_MARKER, rank};
use super::highlights_types::{HighlightKind, HighlightReason, ItemHighlights};
use super::patterns::resolve_pattern_tier;
use super::patterns::types::{PatternTierMatch, PatternTierSubject};
use super::types::ItemView;
use crate::settings::config::FloatThresholdId;
use crate::utils::format::format_float;

fn has_craft_attachment(item: &ItemView) -> bool {
    let mut stickers = item.stickers.iter();
    let mut charms = item.charms.iter();
    stickers.any(|sticker| is_notable(AttachmentKind::Sticker, &sticker.name))
        || charms.any(|charm| is_notable(AttachmentKind::Charm, &charm.name))
}

/// The item's float when it is near either end of what its skin allows.
fn extreme_float(item: &ItemView, threshold: FloatThresholdId) -> Option<f64> {
    let (wear, min, max) = (item.wear?, item.min_wear?, item.max_wear?);
    if threshold == FloatThresholdId::Off || max <= min {
        return None;
    }
    let tail = (max - min) * threshold.fraction();
    (wear <= min + tail || wear >= max - tail).then_some(wear)
}

fn pattern_label(tier: &PatternTierMatch) -> String {
    match tier.seed {
        Some(seed) => format!("{} {SEED_MARKER}{seed}", tier.label),
        None => tier.label.to_owned(),
    }
}

/// Why an item is notable, and its pattern tier if it has one. `threshold` sets how near a skin's
/// min/max float counts as notable ("off" disables it).
pub fn item_highlights(item: &ItemView, threshold: FloatThresholdId) -> ItemHighlights {
    let tier = resolve_pattern_tier(PatternTierSubject {
        name: &item.name,
        paint_seed: item.paint_seed,
        paint_index: item.paint_index,
    });
    let float = extreme_float(item, threshold).map(|wear| HighlightReason {
        kind: HighlightKind::Float,
        label: format!("{FLOAT_LABEL_PREFIX} {}", format_float(wear)),
    });
    let pattern = tier.as_ref().map(|tier| HighlightReason {
        kind: HighlightKind::Pattern,
        label: pattern_label(tier),
    });
    let craft = has_craft_attachment(item).then(|| HighlightReason {
        kind: HighlightKind::Craft,
        label: CRAFT_LABEL.to_owned(),
    });
    ItemHighlights {
        reasons: [float, pattern, craft].into_iter().flatten().collect(),
        tier,
    }
}

impl ItemHighlights {
    /// Lower sorts first: tiered items by tier number, then other highlights, then everything else.
    pub fn rank(&self) -> u32 {
        match self.tier {
            Some(tier) => tier.tier,
            None if self.reasons.is_empty() => rank::NONE,
            None => rank::UNTIERED,
        }
    }

    /// Table sort key, higher first: best rank, with price breaking ties.
    pub fn sort_value(&self, price: Option<f64>) -> f64 {
        -f64::from(self.rank()) * rank::PRICE_SPAN + price.unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::test_items::{charm, item, sticker};
    use crate::settings::config::DEFAULT_FLOAT_THRESHOLD;

    /// An AK-47 Case Hardened from the skin's full 0..1 range.
    fn rifle(wear: f64, paint_seed: Option<u32>) -> ItemView {
        ItemView {
            wear: Some(wear),
            min_wear: Some(0.0),
            max_wear: Some(1.0),
            paint_seed,
            ..item()
        }
    }

    fn highlights(item: &ItemView) -> ItemHighlights {
        item_highlights(item, DEFAULT_FLOAT_THRESHOLD)
    }

    fn labels(highlights: &ItemHighlights) -> Vec<&str> {
        highlights
            .reasons
            .iter()
            .map(|reason| reason.label.as_str())
            .collect()
    }

    #[test]
    fn flags_an_extreme_float_relative_to_the_skins_range_and_shows_it() {
        let result = highlights(&rifle(0.002, None));
        assert_eq!(labels(&result), ["Float 0.0020"]);
        assert_eq!(result.reasons[0].kind, HighlightKind::Float);
        assert_eq!(result.tier, None);
        assert_eq!(labels(&highlights(&rifle(0.98, None))), ["Float 0.9800"]);
    }

    #[test]
    fn tiers_a_blue_gem_and_names_the_seed_in_the_reason() {
        let result = highlights(&rifle(0.5, Some(661)));
        assert_eq!(labels(&result), ["Blue gem #661"]);
        assert_eq!(result.reasons[0].kind, HighlightKind::Pattern);
        let tier = result.tier.unwrap();
        assert_eq!((tier.tier, tier.weapon), (1, "AK-47"));
    }

    #[test]
    fn labels_fade_tiers_with_the_percentage_band() {
        let bayonet = ItemView {
            name: "★ Bayonet | Fade".to_owned(),
            ..rifle(0.5, Some(763))
        };
        assert_eq!(labels(&highlights(&bayonet)), ["100% Fade #763"]);
    }

    #[test]
    fn does_not_tier_seeds_that_are_not_in_the_sourced_lists() {
        let result = highlights(&rifle(0.5, Some(770)));
        assert!(result.reasons.is_empty() && result.tier.is_none());
    }

    #[test]
    fn shows_a_plain_sticker_craft_reason_for_the_right_kind_of_attachment() {
        let crafted = ItemView {
            stickers: vec![sticker("Sticker | crown (FOIL)", None)],
            ..rifle(0.5, None)
        };
        let result = highlights(&crafted);
        assert_eq!(labels(&result), ["Sticker craft"]);
        assert_eq!(result.reasons[0].kind, HighlightKind::Craft);
        assert_eq!(result.tier, None);
        let charmed = ItemView {
            charms: vec![charm("Crown (Foil)", None)],
            ..rifle(0.5, None)
        };
        assert!(highlights(&charmed).reasons.is_empty());
    }

    #[test]
    fn does_not_infer_a_float_highlight_without_usable_bounds() {
        for (min_wear, max_wear) in [(None, None), (Some(0.0), None), (Some(0.5), Some(0.5))] {
            let unknown = ItemView {
                min_wear,
                max_wear,
                ..rifle(0.002, None)
            };
            assert!(highlights(&unknown).reasons.is_empty());
        }
    }

    #[test]
    fn scores_gem_phases_by_paint_kit_with_no_seed_in_the_label() {
        let doppler = |paint_index| ItemView {
            name: "★ Karambit | Doppler".to_owned(),
            paint_index: Some(paint_index),
            ..rifle(0.5, Some(12))
        };
        let sapphire = highlights(&doppler(416));
        assert_eq!(labels(&sapphire), ["Sapphire"]);
        assert_eq!(sapphire.tier.map(|tier| tier.tier), Some(1));
        assert!(highlights(&doppler(418)).reasons.is_empty());
    }

    #[test]
    fn keeps_a_float_reason_beside_the_pattern_tier() {
        let result = highlights(&rifle(0.002, Some(661)));
        assert_eq!(labels(&result), ["Float 0.0020", "Blue gem #661"]);
    }

    #[test]
    fn ranks_tiered_items_by_tier_then_other_highlights_then_the_rest() {
        let rank = |wear, seed| highlights(&rifle(wear, seed)).rank();
        assert_eq!(rank(0.5, Some(661)), 1);
        assert_eq!(rank(0.5, Some(11)), 3);
        assert!(3 < rank(0.002, None) && rank(0.002, None) < rank(0.5, None));
    }

    #[test]
    fn sorts_a_better_tier_above_any_price_and_breaks_ties_by_price() {
        let value = |seed, price| highlights(&rifle(0.5, Some(seed))).sort_value(Some(price));
        assert!(value(661, 900.0) > value(661, 10.0));
        assert!(value(661, 10.0) > value(11, 50_000.0));
        assert_eq!(highlights(&rifle(0.5, Some(661))).sort_value(None), -1e9);
    }

    #[test]
    fn the_threshold_widens_narrows_or_removes_the_float_highlight() {
        let flagged = |wear, threshold| {
            let result = item_highlights(&rifle(wear, None), threshold);
            result
                .reasons
                .iter()
                .any(|reason| reason.kind == HighlightKind::Float)
        };
        assert!(!flagged(0.05, FloatThresholdId::Three));
        assert!(flagged(0.05, FloatThresholdId::Ten));
        assert!(!flagged(0.02, FloatThresholdId::One));
        assert!(flagged(0.005, FloatThresholdId::One));
        // "Off" ignores even a float exactly at the end of its range.
        assert!(!flagged(0.0, FloatThresholdId::Off));
        let gem = item_highlights(&rifle(0.002, Some(661)), FloatThresholdId::Off);
        assert_eq!(labels(&gem), ["Blue gem #661"]);
    }
}
