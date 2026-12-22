use super::float_bar_config::{FLOAT_SCALE_MAX, FLOAT_SCALE_MIN, LAST_WEAR_BAND, WEAR_BANDS};
use super::float_bar_types::{BarSpan, WearBand};

const PERCENT: f64 = 100.0;

/// The float when it is real and finite: the only kind the app can place on the bar or print.
pub fn on_scale(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

pub fn clamp_to_scale(value: f64) -> f64 {
    value.clamp(FLOAT_SCALE_MIN, FLOAT_SCALE_MAX)
}

/// Where a float sits on the 0..1 bar, as a percentage; out-of-scale values stick to the ends.
pub fn float_position(value: f64) -> f64 {
    ((clamp_to_scale(value) - FLOAT_SCALE_MIN) * PERCENT) / (FLOAT_SCALE_MAX - FLOAT_SCALE_MIN)
}

/// The wear band a float falls in, or `None` when it is not a number.
pub fn wear_band_for(value: Option<f64>) -> Option<WearBand> {
    let clamped = clamp_to_scale(on_scale(value)?);
    let band = WEAR_BANDS.iter().find(|band| clamped < band.max);
    Some(*band.unwrap_or(&LAST_WEAR_BAND))
}

/// A band's width as a percentage of the bar.
pub fn band_width(band: &WearBand) -> f64 {
    float_position(band.max) - float_position(band.min)
}

/// The skin's own float range as a span on the bar, or `None` when it is unknown or empty.
pub fn float_range_span(min_wear: Option<f64>, max_wear: Option<f64>) -> Option<BarSpan> {
    let start = float_position(on_scale(min_wear)?);
    let end = float_position(on_scale(max_wear)?);
    (end > start).then_some(BarSpan { start, end })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::float_bar_types::WearBandId;

    fn band(value: f64) -> Option<WearBandId> {
        wear_band_for(Some(value)).map(|band| band.id)
    }

    #[test]
    fn boundaries_go_in_the_higher_band() {
        assert_eq!(band(0.0), Some(WearBandId::FactoryNew));
        assert_eq!(band(0.0699), Some(WearBandId::FactoryNew));
        assert_eq!(band(0.07), Some(WearBandId::MinimalWear));
        assert_eq!(band(0.15), Some(WearBandId::FieldTested));
        assert_eq!(band(0.38), Some(WearBandId::WellWorn));
        assert_eq!(band(0.45), Some(WearBandId::BattleScarred));
    }

    #[test]
    fn one_stays_in_the_last_band_and_out_of_scale_values_clamp() {
        assert_eq!(band(1.0), Some(WearBandId::BattleScarred));
        assert_eq!(band(1.4), Some(WearBandId::BattleScarred));
        assert_eq!(band(-0.2), Some(WearBandId::FactoryNew));
    }

    #[test]
    fn missing_or_non_finite_floats_have_no_band() {
        assert_eq!(wear_band_for(None), None);
        assert_eq!(band(f64::NAN), None);
    }

    #[test]
    fn positions_map_the_scale_to_percentages_and_clamp() {
        for (value, position) in [
            (0.0, 0.0),
            (0.5, 50.0),
            (1.0, 100.0),
            (2.0, 100.0),
            (-1.0, 0.0),
        ] {
            assert_eq!(float_position(value), position);
        }
    }

    #[test]
    fn only_finite_numbers_are_on_the_scale() {
        assert_eq!(on_scale(Some(0.3)), Some(0.3));
        assert_eq!(on_scale(Some(f64::NAN)), None);
        assert_eq!(on_scale(Some(f64::INFINITY)), None);
        assert_eq!(on_scale(None), None);
    }

    #[test]
    fn clamps_to_the_scale() {
        assert_eq!(clamp_to_scale(1.5), 1.0);
        assert_eq!(clamp_to_scale(-2.0), 0.0);
        assert_eq!(clamp_to_scale(0.4), 0.4);
    }

    #[test]
    fn band_widths_add_up_to_the_whole_bar() {
        let total: f64 = WEAR_BANDS.iter().map(band_width).sum();
        assert!((total - 100.0).abs() < 1e-9);
    }

    #[test]
    fn the_range_span_shades_the_skins_own_range() {
        let span = float_range_span(Some(0.06), Some(0.8)).unwrap();
        assert!((span.start - 6.0).abs() < 1e-9);
        assert!((span.end - 80.0).abs() < 1e-9);
        let clamped = float_range_span(Some(-0.5), Some(1.5));
        assert_eq!(
            clamped,
            Some(BarSpan {
                start: 0.0,
                end: 100.0
            })
        );
    }

    #[test]
    fn no_span_when_a_bound_is_missing_or_the_range_is_empty() {
        assert_eq!(float_range_span(None, Some(0.5)), None);
        assert_eq!(float_range_span(Some(0.1), None), None);
        assert_eq!(float_range_span(Some(0.5), Some(0.2)), None);
        assert_eq!(float_range_span(Some(0.3), Some(0.3)), None);
    }
}
