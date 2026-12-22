//! Which columns fit a table's width, and how wide each one is.

use super::config::{COLUMN_GAP, EDGE_PADDING};
use super::types::Column;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Size {
    /// A share of what the other columns leave.
    Share(f32),
    Fixed(f32),
}

/// How wide a column is, and whether it may go when there is no room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    size: Size,
    /// Below this its content would not be whole.
    min: f32,
    hide_priority: Option<u32>,
}

impl Track {
    /// `share` parts of the spare width, but never less than `min`.
    pub const fn share(share: f32, min: f32) -> Self {
        Self {
            size: Size::Share(share),
            min,
            hide_priority: None,
        }
    }

    pub const fn fixed(width: f32) -> Self {
        Self {
            size: Size::Fixed(width),
            min: width,
            hide_priority: None,
        }
    }

    /// Goes when there is no room, the lowest priority first.
    pub const fn optional(mut self, priority: u32) -> Self {
        self.hide_priority = Some(priority);
        self
    }
}

pub trait Fittable: Clone {
    fn track(&self) -> Track;
}

impl<R> Fittable for Column<R> {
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

/// What a row needs to show `columns` at their minimums: its padding, the fixed `leading` tracks
/// (the tick boxes), every column's floor, and the gap between each pair of tracks.
fn required_width<'a, C: Fittable + 'a>(
    columns: impl IntoIterator<Item = &'a C>,
    leading: &[f32],
) -> f32 {
    let mut tracks = leading.len();
    let mut width = 2.0 * EDGE_PADDING + leading.iter().sum::<f32>();
    for column in columns {
        tracks += 1;
        width += column.track().min;
    }
    (1..tracks).fold(width, |width, _| width + COLUMN_GAP)
}

fn fit_columns<C: Fittable>(columns: &[C], available: f32, leading: &[f32]) -> Vec<C> {
    let mut kept: Vec<(usize, &C)> = columns.iter().enumerate().collect();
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
    kept.into_iter().map(|(_, column)| column.clone()).collect()
}

/// The full set, thinned to fit; or, when even its required columns do not fit, the compact set.
/// Decided from the table's own width, so a table in a side pane goes compact in a wide window too.
pub fn fit_layout<C: Fittable>(
    columns: &[C],
    compact: Option<&[C]>,
    available: f32,
    leading: &[f32],
) -> Fitted<C> {
    let required = columns
        .iter()
        .filter(|column| column.track().hide_priority.is_none());
    match compact {
        Some(compact) if required_width(required, leading) > available => Fitted {
            compact: true,
            columns: fit_columns(compact, available, leading),
        },
        _ => Fitted {
            compact: false,
            columns: fit_columns(columns, available, leading),
        },
    }
}

/// Shares out `available` as CSS grid does with `minmax(min, share)`: a column whose share would be
/// below its minimum gets the minimum, and the others share what is left.
pub fn track_widths<C: Fittable>(columns: &[C], available: f32, leading: &[f32]) -> Vec<f32> {
    let tracks: Vec<Track> = columns.iter().map(Fittable::track).collect();
    let nothing: [&C; 0] = [];
    // The gaps, the padding and the leading tracks.
    let gaps = (0..tracks.len()).fold(0.0, |gaps, _| gaps + COLUMN_GAP);
    let gaps = if leading.is_empty() && !tracks.is_empty() {
        gaps - COLUMN_GAP
    } else {
        gaps
    };
    let mut room = available - required_width(nothing, leading) - gaps;
    let mut widths: Vec<Option<f32>> = tracks
        .iter()
        .map(|track| match track.size {
            Size::Fixed(width) => Some(width),
            Size::Share(_) => None,
        })
        .collect();
    room -= widths.iter().flatten().sum::<f32>();
    loop {
        let open = || {
            let pairs = tracks.iter().zip(&widths).enumerate();
            pairs.filter_map(|(index, (track, width))| match (track.size, width) {
                (Size::Share(share), None) => Some((index, share, track.min)),
                _ => None,
            })
        };
        let shares: f32 = open().map(|(_, share, _)| share).sum();
        let unit = room.max(0.0) / shares.max(f32::MIN_POSITIVE);
        let floored = open().find(|&(_, share, min)| unit * share < min);
        if let Some((index, _, min)) = floored {
            widths[index] = Some(min);
            room -= min;
            continue;
        }
        let flexible: Vec<_> = open().map(|(index, share, _)| (index, share)).collect();
        for (index, share) in flexible {
            widths[index] = Some(unit * share);
        }
        return widths.into_iter().flatten().collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Test(&'static str, Track);

    impl Fittable for Test {
        fn track(&self) -> Track {
            self.1
        }
    }

    const FULL: [Test; 3] = [
        Test("item", Track::share(4.0, 200.0)),
        Test("type", Track::share(1.0, 80.0).optional(1)),
        Test("price", Track::share(1.0, 100.0)),
    ];
    const COMPACT: [Test; 2] = [
        Test("item", Track::share(1.0, 0.0)),
        Test("price", Track::fixed(92.0)),
    ];

    fn fit(width: f32) -> (bool, Vec<&'static str>) {
        let fitted = fit_layout(&FULL, Some(&COMPACT), width, &[28.0]);
        let ids = fitted.columns.iter().map(|column| column.0).collect();
        (fitted.compact, ids)
    }

    // Required: 32 padding + 28 tick box + 200 + 100 + 2 gaps of 12 = 384; Type adds 80 + 12.
    #[test]
    fn keeps_every_column_when_the_tables_own_width_fits_them() {
        assert_eq!(fit(476.0), (false, vec!["item", "type", "price"]));
    }

    #[test]
    fn hides_optional_columns_first_then_goes_compact_below_the_required_width() {
        assert_eq!(fit(475.0), (false, vec!["item", "price"]));
        assert_eq!(fit(384.0), (false, vec!["item", "price"]));
        assert_eq!(fit(383.0), (true, vec!["item", "price"]));
        let narrow = fit_layout(&FULL, Some(&COMPACT), 383.0, &[28.0]);
        assert_eq!(narrow.columns[0], COMPACT[0]);
    }

    #[test]
    fn stays_full_without_a_compact_set() {
        assert!(!fit_layout(&FULL, None, 100.0, &[28.0]).compact);
    }

    #[test]
    fn the_lowest_priority_goes_first() {
        let columns = [
            Test("a", Track::share(1.0, 100.0).optional(2)),
            Test("b", Track::share(1.0, 100.0).optional(1)),
            Test("c", Track::share(1.0, 100.0)),
        ];
        let fitted = fit_layout(&columns, None, 250.0, &[]);
        let ids: Vec<_> = fitted.columns.iter().map(|column| column.0).collect();
        assert_eq!(ids, ["a", "c"]);
    }

    #[test]
    fn the_spare_width_is_shared_out() {
        // 32 padding, 28 tick box and 3 gaps leave 604 for 6 shares.
        let widths = track_widths(&FULL, 700.0, &[28.0]);
        let unit = 604.0 / 6.0;
        assert_eq!(widths, [unit * 4.0, unit, unit]);
        // Without a tick box there is one gap less: 700 - 32 - 24.
        let unit = 644.0 / 6.0;
        assert_eq!(track_widths(&FULL, 700.0, &[]), [unit * 4.0, unit, unit]);
    }

    #[test]
    fn a_column_stops_at_its_minimum_and_the_others_share_the_rest() {
        // 500 - 32 - 24 = 444. A sixth is 74, below both minimums, so the item gets the rest.
        assert_eq!(track_widths(&FULL, 500.0, &[]), [264.0, 80.0, 100.0]);
        // 300 - 32 - 28 - 24 = 216 for the item and a fixed price.
        assert_eq!(track_widths(&COMPACT, 300.0, &[28.0]), [124.0, 92.0]);
    }
}
