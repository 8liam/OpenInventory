//! Which columns fit a table's width.

use super::config::{COLUMN_GAP, HORIZONTAL_PADDING};
use super::types::{DataTableColumn, Track};
use crate::dom::px;

pub trait Fittable: Clone {
    fn track(&self) -> Track;
}

impl<R> Fittable for DataTableColumn<R> {
    fn track(&self) -> Track {
        self.track
    }
}

/// The columns that fit, and whether they are the compact set.
#[derive(Clone, Debug, PartialEq)]
pub struct Fitted<C> {
    pub compact: bool,
    pub columns: Vec<C>,
}

/// A column's grid track: its flexible width, floored at its minimum so its content never clips.
pub fn column_track(track: Track) -> String {
    track.min_width.map_or_else(
        || track.width.to_owned(),
        |min| format!("minmax({}, {})", px(min), track.width),
    )
}

/// Px the row needs to show `columns` at their minimums: the row's padding, the fixed leading
/// tracks (the checkbox column), every column's floor, and the gap between each pair of tracks.
fn required_width<'a, C: Fittable + 'a>(
    columns: impl IntoIterator<Item = &'a C>,
    leading: &[f64],
) -> f64 {
    let mut tracks = leading.len();
    let mut width = HORIZONTAL_PADDING + leading.iter().sum::<f64>();
    for column in columns {
        tracks += 1;
        width += column.track().min_width.unwrap_or(0.0);
    }
    (1..tracks).fold(width, |width, _| width + COLUMN_GAP)
}

/// Drops optional columns (lowest `hide_priority` first) until the rest fit `available` px at
/// their minimum widths. Columns without a priority always stay. Unmeasured: every column.
fn fit_columns<C: Fittable>(columns: &[C], available: Option<f64>, leading: &[f64]) -> Vec<C> {
    let mut kept: Vec<(usize, &C)> = columns.iter().enumerate().collect();
    if let Some(available) = available {
        let mut droppable: Vec<(u32, usize)> = kept
            .iter()
            .filter_map(|&(index, column)| Some((column.track().hide_priority?, index)))
            .collect();
        droppable.sort_unstable();
        for (_, dropped) in droppable {
            if required_width(kept.iter().map(|&(_, column)| column), leading) <= available {
                break;
            }
            kept.retain(|&(index, _)| index != dropped);
        }
    }
    kept.into_iter().map(|(_, column)| column.clone()).collect()
}

/// The full column set, thinned to fit; or, when even its required columns don't fit, the
/// compact set. Decided from the table's own width, so a table in a side pane goes compact even
/// on a wide window.
pub fn fit_layout<C: Fittable>(
    columns: &[C],
    compact: Option<&[C]>,
    available: Option<f64>,
    leading: &[f64],
) -> Fitted<C> {
    let required = columns
        .iter()
        .filter(|column| column.track().hide_priority.is_none());
    let too_narrow =
        available.is_some_and(|available| required_width(required, leading) > available);
    match compact {
        Some(compact) if too_narrow => Fitted {
            compact: true,
            columns: fit_columns(compact, available, leading),
        },
        _ => Fitted {
            compact: false,
            columns: fit_columns(columns, available, leading),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Column(&'static str, Track);

    impl Fittable for Column {
        fn track(&self) -> Track {
            self.1
        }
    }

    const FULL: [Column; 3] = [
        Column("item", Track::new("4fr").min(200.0)),
        Column("type", Track::new("1fr").min(80.0).optional(1)),
        Column("price", Track::new("1fr").min(100.0)),
    ];
    const COMPACT: [Column; 2] = [
        Column("item", Track::new("minmax(0, 1fr)")),
        Column("price", Track::new("92px")),
    ];

    fn fit(width: Option<f64>) -> (bool, Vec<&'static str>) {
        let fitted = fit_layout(&FULL, Some(&COMPACT), width, &[28.0]);
        let ids = fitted.columns.iter().map(|column| column.0).collect();
        (fitted.compact, ids)
    }

    // Required: 32 padding + 28 checkbox + 200 + 100 + 2 gaps of 12 = 384; Type adds 80 + 12.
    #[test]
    fn keeps_every_column_when_the_tables_own_width_fits_them() {
        assert_eq!(fit(Some(476.0)), (false, vec!["item", "type", "price"]));
    }

    #[test]
    fn hides_optional_columns_first_then_goes_compact_below_the_required_width() {
        assert_eq!(fit(Some(475.0)), (false, vec!["item", "price"]));
        assert_eq!(fit(Some(384.0)), (false, vec!["item", "price"]));
        assert_eq!(fit(Some(383.0)), (true, vec!["item", "price"]));
        let narrow = fit_layout(&FULL, Some(&COMPACT), Some(383.0), &[28.0]);
        assert_eq!(narrow.columns[0], COMPACT[0]);
    }

    #[test]
    fn uses_the_full_layout_before_the_width_is_measured_or_with_no_compact_set() {
        assert_eq!(fit(None), (false, vec!["item", "type", "price"]));
        let fitted = fit_layout(&FULL, None, Some(100.0), &[28.0]);
        assert!(!fitted.compact);
    }

    #[test]
    fn the_lowest_priority_goes_first() {
        let columns = [
            Column("a", Track::new("1fr").min(100.0).optional(2)),
            Column("b", Track::new("1fr").min(100.0).optional(1)),
            Column("c", Track::new("1fr").min(100.0)),
        ];
        let fitted = fit_layout(&columns, None, Some(250.0), &[]);
        let ids: Vec<_> = fitted.columns.iter().map(|column| column.0).collect();
        assert_eq!(ids, ["a", "c"]);
    }

    #[test]
    fn a_minimum_becomes_a_minmax_track() {
        assert_eq!(column_track(FULL[0].1), "minmax(200px, 4fr)");
        assert_eq!(column_track(COMPACT[1].1), "92px");
    }
}
