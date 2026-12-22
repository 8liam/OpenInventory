//! Puts rows in order.

use super::types::SortValue;
use icu_collator::{Collator, CollatorBorrowed};
use oi_core::items::item_sort_config::SortDirection;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

/// The order of names for people, like `Intl.Collator`. `None` cannot happen while the data is part
/// of the program.
static COLLATOR: LazyLock<Option<CollatorBorrowed<'static>>> =
    LazyLock::new(|| Collator::try_new(Default::default(), Default::default()).ok());

pub fn compare_text(a: &str, b: &str) -> Ordering {
    match &*COLLATOR {
        Some(collator) => collator.compare(a, b),
        None => a.cmp(b),
    }
}

/// Missing values go last, whichever the direction. A column has texts or numbers and not both; if
/// they were ever mixed, numbers would go first.
pub fn compare_sort_values(
    a: &SortValue<'_>,
    b: &SortValue<'_>,
    direction: SortDirection,
) -> Ordering {
    use SortValue::{Missing, Number, Text};
    let ascending = match (a, b) {
        (Missing, Missing) => return Ordering::Equal,
        (Missing, _) => return Ordering::Greater,
        (_, Missing) => return Ordering::Less,
        // The fallback only matters for NaN, where a sort needs some fixed order.
        (Number(a), Number(b)) => a.partial_cmp(b).unwrap_or_else(|| a.total_cmp(b)),
        (Text(a), Text(b)) => compare_text(a, b),
        (Number(_), Text(_)) => Ordering::Less,
        (Text(_), Number(_)) => Ordering::Greater,
    };
    match direction {
        SortDirection::Asc => ascending,
        SortDirection::Desc => ascending.reverse(),
    }
}

/// Sorts rows, and remembers the place of each for as long as the ordering is the same. A filter
/// keeps rows in their relative order, so while a search narrows the list nothing is compared.
pub struct Sorter<R> {
    ranks: HashMap<*const R, usize>,
    /// The rows of the last full sort. It keeps their addresses from being used again.
    ranked: Vec<Arc<R>>,
}

impl<R> Default for Sorter<R> {
    fn default() -> Self {
        Self {
            ranks: HashMap::new(),
            ranked: Vec::new(),
        }
    }
}

impl<R> Sorter<R> {
    /// For another column, direction or way to work out a value.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    pub fn sort(
        &mut self,
        rows: &[Arc<R>],
        value: impl for<'a> Fn(&'a R) -> SortValue<'a>,
        direction: SortDirection,
    ) -> Vec<Arc<R>> {
        if let Some(ordered) = self.by_rank(rows) {
            return ordered;
        }
        let mut keyed: Vec<_> = rows.iter().map(|row| (value(row), row)).collect();
        keyed.sort_by(|(a, _), (b, _)| compare_sort_values(a, b, direction));
        self.ranked = keyed.into_iter().map(|(_, row)| Arc::clone(row)).collect();
        let places = self.ranked.iter().enumerate();
        self.ranks = places.map(|(rank, row)| (Arc::as_ptr(row), rank)).collect();
        self.ranked.clone()
    }

    /// `None` when a row has no rank, or is there twice, which ranks cannot express.
    fn by_rank(&self, rows: &[Arc<R>]) -> Option<Vec<Arc<R>>> {
        let mut slots: Vec<Option<&Arc<R>>> = vec![None; self.ranked.len()];
        for row in rows {
            let slot = slots.get_mut(*self.ranks.get(&Arc::as_ptr(row))?)?;
            if slot.replace(row).is_some() {
                return None;
            }
        }
        Some(slots.into_iter().flatten().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn sorted(direction: SortDirection) -> Vec<Option<f64>> {
        let mut values = vec![Some(2.0), None, Some(10.0), Some(1.0)];
        values.sort_by(|&a, &b| compare_sort_values(&a.into(), &b.into(), direction));
        values
    }

    #[test]
    fn puts_missing_values_last_in_both_directions() {
        let ascending = [Some(1.0), Some(2.0), Some(10.0), None];
        assert_eq!(sorted(SortDirection::Asc), ascending);
        let descending = [Some(10.0), Some(2.0), Some(1.0), None];
        assert_eq!(sorted(SortDirection::Desc), descending);
    }

    #[test]
    fn a_nan_does_not_upset_the_sort() {
        let mut values = [f64::NAN, 3.0, -f64::NAN, 1.0, f64::NAN, 2.0].map(SortValue::Number);
        values.sort_by(|a, b| compare_sort_values(a, b, SortDirection::Asc));
        assert_eq!(values[1..4], [1.0, 2.0, 3.0].map(SortValue::Number));
    }

    /// The order `[...].sort(new Intl.Collator().compare)` gives in Node 24.
    #[test]
    fn names_are_ordered_as_people_read_them() {
        let mut names = [
            "zebra",
            "\u{2605} Karambit",
            "AK-47",
            "ak-47",
            "\u{c9}clair",
            "Zebra",
            "10 Year",
            "eclipse",
            "AWP",
        ];
        names.sort_by(|a, b| compare_text(a, b));
        assert_eq!(
            names,
            [
                "\u{2605} Karambit",
                "10 Year",
                "ak-47",
                "AK-47",
                "AWP",
                "\u{c9}clair",
                "eclipse",
                "zebra",
                "Zebra",
            ]
        );
    }

    /// A sorter, and how many values it has asked for.
    struct Counted {
        sorter: Sorter<u32>,
        asked: Cell<usize>,
    }

    impl Counted {
        fn sort(&mut self, rows: &[&Arc<u32>]) -> Vec<u32> {
            let rows: Vec<_> = rows.iter().copied().cloned().collect();
            let asked = &self.asked;
            // Written in place, so that it may return a value for as long as the row lives.
            let sorted = self.sorter.sort(
                &rows,
                |row| {
                    asked.set(asked.get() + 1);
                    SortValue::Number(f64::from(*row))
                },
                SortDirection::Asc,
            );
            sorted.iter().map(|row| **row).collect()
        }
    }

    #[test]
    fn a_narrowed_list_is_ordered_without_sorting_it_again() {
        let [one, two, three] = [1, 2, 3].map(Arc::new);
        let mut counted = Counted {
            sorter: Sorter::default(),
            asked: Cell::new(0),
        };
        assert_eq!(counted.sort(&[&three, &one, &two]), [1, 2, 3]);
        assert_eq!(counted.sort(&[&three, &one]), [1, 3]);
        assert_eq!(counted.asked.get(), 3);
        // A row it has not seen, and one that is there twice, need a real sort.
        let zero = Arc::new(0);
        assert_eq!(counted.sort(&[&three, &zero]), [0, 3]);
        assert_eq!(counted.asked.get(), 5);
        assert_eq!(counted.sort(&[&three, &zero, &three]), [0, 3, 3]);
        assert_eq!(counted.asked.get(), 8);
    }
}
