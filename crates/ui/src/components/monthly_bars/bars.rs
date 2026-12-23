use super::config::{
    FULL_MONTH_MAX, HEIGHT, LABEL_RESERVE, LABELLED_MAX, MAX_MONTHS, MIN_BAR, MONTH_SEPARATOR,
};
use oi_core::cases::types::MonthCount;

/// How a month is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub height: f32,
    /// The month below the bar; `None` where there are too many to name each.
    pub label: Option<String>,
}

/// The months there is room for: the latest ones.
pub fn shown(months: &[MonthCount]) -> &[MonthCount] {
    &months[months.len().saturating_sub(MAX_MONTHS)..]
}

pub fn bars(months: &[MonthCount]) -> Vec<Bar> {
    let most = months.iter().map(|month| month.count).max().unwrap_or(0);
    let bar = |month: &MonthCount| {
        #[expect(clippy::cast_possible_truncation, reason = "0 to 1")]
        let share = (f64::from(month.count) / f64::from(most.max(1))) as f32;
        if months.len() > LABELLED_MAX {
            return Bar {
                height: HEIGHT * share,
                label: None,
            };
        }
        let height = (HEIGHT - LABEL_RESERVE) * share;
        let number = month.month.split(MONTH_SEPARATOR).nth(1);
        let label = number.filter(|_| months.len() > FULL_MONTH_MAX);
        Bar {
            height: if month.count == 0 {
                0.0
            } else {
                height.max(MIN_BAR)
            },
            label: Some(label.unwrap_or(&month.month).to_owned()),
        }
    };
    months.iter().map(bar).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn months(counts: &[u32]) -> Vec<MonthCount> {
        let month = |(index, count): (usize, &u32)| MonthCount {
            month: format!("2026-{:02}", index + 1),
            count: *count,
        };
        counts.iter().enumerate().map(month).collect()
    }

    #[test]
    fn a_bar_is_a_share_of_the_tallest_and_a_small_month_still_shows() {
        let bars = bars(&months(&[1000, 500, 1, 0]));
        let heights: Vec<_> = bars.iter().map(|bar| bar.height).collect();
        assert_eq!(heights, [80.0, 40.0, 2.0, 0.0]);
    }

    #[test]
    fn months_are_named_in_full_then_by_number_then_not_at_all() {
        let label = |count: usize| bars(&months(&vec![1; count])).remove(0).label;
        assert_eq!(label(6).as_deref(), Some("2026-01"));
        assert_eq!(label(7).as_deref(), Some("01"));
        assert_eq!(label(12).as_deref(), Some("01"));
        assert_eq!(label(13), None);
    }

    #[test]
    fn only_the_latest_two_years_are_shown() {
        let months = months(&[1; 30]);
        assert_eq!(shown(&months).len(), 24);
        assert_eq!(shown(&months)[0].month, "2026-07");
        assert_eq!(shown(&months[..3]).len(), 3);
        assert!(bars(&[]).is_empty());
    }
}
