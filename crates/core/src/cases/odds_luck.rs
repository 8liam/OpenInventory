use super::config::luck_axis::{HALF_WIDTH, NORMAL_RANGE};
use super::odds_luck_types::{LuckStatus, OddsLuck};

const PERCENT: f64 = 100.0;
const AXIS_SPAN: f64 = HALF_WIDTH * 2.0;

/// Axis position, 0-100, for a deviation in standard deviations; clamped to the axis ends.
pub fn axis_position(deviation: f64) -> f64 {
    (deviation.clamp(-HALF_WIDTH, HALF_WIDTH) + HALF_WIDTH) / AXIS_SPAN * PERCENT
}

fn status_of(deviation: f64) -> LuckStatus {
    if deviation < -NORMAL_RANGE {
        LuckStatus::Low
    } else if deviation > NORMAL_RANGE {
        LuckStatus::High
    } else {
        LuckStatus::Normal
    }
}

/// Compares a tier's pull count with what the odds predict, using the binomial spread so that rare
/// tiers and small histories are judged fairly. `odds_percent` is the published chance, 0-100.
pub fn compare_to_odds(count: u32, total: u32, odds_percent: f64) -> OddsLuck {
    let total = f64::from(total);
    let chance = odds_percent / PERCENT;
    let expected = total * chance;
    let spread = (total * chance * (1.0 - chance)).sqrt();
    let deviation = if spread == 0.0 {
        0.0
    } else {
        (f64::from(count) - expected) / spread
    };
    OddsLuck {
        expected,
        deviation,
        position: axis_position(deviation),
        status: status_of(deviation),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_equal_to_the_expectation_sits_at_the_centre_and_is_normal() {
        assert_eq!(
            compare_to_odds(50, 100, 50.0),
            OddsLuck {
                expected: 50.0,
                deviation: 0.0,
                position: 50.0,
                status: LuckStatus::Normal,
            }
        );
    }

    #[test]
    fn counts_far_from_the_expectation_are_flagged_low_or_high() {
        assert_eq!(compare_to_odds(0, 1000, 50.0).status, LuckStatus::Low);
        assert_eq!(compare_to_odds(1000, 1000, 50.0).status, LuckStatus::High);
    }

    #[test]
    fn a_rare_tier_is_judged_against_its_own_spread_not_the_raw_gap() {
        let luck = compare_to_odds(1, 412, 0.256);
        assert_eq!(luck.status, LuckStatus::Normal);
        assert!(luck.deviation.abs() < 0.2);
    }

    #[test]
    fn positions_clamp_to_the_axis_ends() {
        assert_eq!(axis_position(-99.0), 0.0);
        assert_eq!(axis_position(99.0), 100.0);
    }

    #[test]
    fn an_empty_history_has_no_spread_and_counts_as_normal() {
        assert_eq!(compare_to_odds(0, 0, 50.0).status, LuckStatus::Normal);
    }
}
