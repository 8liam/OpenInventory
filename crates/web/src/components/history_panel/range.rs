//! Which points a range keeps.

use super::config::{HistoryRange, RangeWindow};
use oi_core::items::dashboard_types::HistoryPoint;

/// Earliest timestamp included by a range, or none for everything. `year_start` gives the start of
/// the year a timestamp is in, in the user's zone.
pub fn range_start(
    range: HistoryRange,
    now: i64,
    year_start: impl FnOnce(i64) -> i64,
) -> Option<i64> {
    match range.window() {
        RangeWindow::Last(span) => Some(now - span),
        RangeWindow::YearToDate => Some(year_start(now)),
        RangeWindow::Everything => None,
    }
}

/// The points from `start` on, or all of them without one.
pub fn points_from(
    history: &[HistoryPoint],
    start: Option<i64>,
) -> impl Iterator<Item = &HistoryPoint> {
    let kept = move |point: &&HistoryPoint| start.is_none_or(|start| point.taken_at >= start);
    history.iter().filter(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-06-15T12:00Z.
    const NOW: i64 = 1_781_524_800_000;
    const DAY: i64 = 86_400_000;
    /// 2026-01-01T00:00Z.
    const YEAR_START: i64 = 1_767_225_600_000;

    fn start(range: HistoryRange) -> Option<i64> {
        range_start(range, NOW, |now| {
            assert_eq!(now, NOW);
            YEAR_START
        })
    }

    #[test]
    fn a_range_starts_its_window_before_now_and_all_time_has_no_start() {
        assert_eq!(start(HistoryRange::All), None);
        assert_eq!(start(HistoryRange::Day), Some(NOW - DAY));
        assert_eq!(start(HistoryRange::Week), Some(NOW - 7 * DAY));
        assert_eq!(start(HistoryRange::Month), Some(NOW - 30 * DAY));
        assert_eq!(start(HistoryRange::Quarter), Some(NOW - 90 * DAY));
        assert_eq!(start(HistoryRange::YearToDate), Some(YEAR_START));
    }

    #[test]
    fn a_range_keeps_the_points_inside_its_window() {
        let history: Vec<HistoryPoint> = (0..10)
            .map(|index| HistoryPoint {
                taken_at: NOW - (9 - index) * DAY,
                total_value: 0.0,
                inventory_value: 0.0,
                storage_value: 0.0,
            })
            .collect();
        let kept = |range| points_from(&history, start(range)).count();
        assert_eq!(kept(HistoryRange::All), 10);
        assert_eq!(kept(HistoryRange::Week), 8);
        assert_eq!(kept(HistoryRange::Day), 2);
    }
}
