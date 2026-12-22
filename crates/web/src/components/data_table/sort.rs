//! Ordering rows, with the comparison of texts left to the caller.

use super::types::{SortDirection, SortValue};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::Hash;

/// Ascending order, or descending; missing values always go last, whichever the direction. A
/// column's keys are all texts or all numbers; if they were ever mixed, numbers would go first.
pub fn compare_sort_values<Text>(
    a: &SortValue<Text>,
    b: &SortValue<Text>,
    direction: SortDirection,
    compare_text: impl Fn(&Text, &Text) -> Ordering,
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

/// The place of every row in the last full sort, by the row's identity.
pub type Ranks<Id> = HashMap<Id, usize>;

/// `sort_all(rows)`, reusing the order of an earlier, larger sort. A filter keeps rows in their
/// relative order, so while every row already has a rank (a search narrowing the list) they are
/// placed by rank, ties included, without comparing anything. Use one `ranks` map per ordering.
pub fn cached_sort<T: Clone, Id: Eq + Hash>(
    rows: &[T],
    ranks: &mut Ranks<Id>,
    id: impl Fn(&T) -> Id,
    sort_all: impl FnOnce(&[T]) -> Vec<T>,
) -> Vec<T> {
    if let Some(ranked) = by_rank(rows, ranks, &id) {
        return ranked;
    }
    let sorted = sort_all(rows);
    *ranks = sorted
        .iter()
        .enumerate()
        .map(|(rank, row)| (id(row), rank))
        .collect();
    sorted
}

/// `None` when a row has no rank, or is there twice, which ranks can't express.
fn by_rank<T: Clone, Id: Eq + Hash>(
    rows: &[T],
    ranks: &Ranks<Id>,
    id: impl Fn(&T) -> Id,
) -> Option<Vec<T>> {
    let mut slots: Vec<Option<&T>> = vec![None; ranks.len()];
    for row in rows {
        let slot = slots.get_mut(*ranks.get(&id(row))?)?;
        if slot.replace(row).is_some() {
            return None;
        }
    }
    Some(slots.into_iter().flatten().cloned().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(direction: SortDirection) -> Vec<Option<f64>> {
        let mut values = vec![Some(2.0), None, Some(10.0), Some(1.0)];
        values.sort_by(|&a, &b| compare_sort_values(&a.into(), &b.into(), direction, String::cmp));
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
        values.sort_by(|a, b| compare_sort_values(a, b, SortDirection::Asc, String::cmp));
        assert_eq!(values[1..4], [1.0, 2.0, 3.0].map(SortValue::Number));
    }

    fn sort_all(rows: &[u32]) -> Vec<u32> {
        let mut rows = rows.to_vec();
        rows.sort_unstable();
        rows
    }

    #[test]
    fn orders_a_narrowed_list_without_sorting_it_again() {
        let mut ranks = Ranks::new();
        cached_sort(&[3, 1, 2], &mut ranks, |&row| row, sort_all);
        let narrowed = cached_sort(&[3, 1], &mut ranks, |&row| row, |_| panic!("sorted again"));
        assert_eq!(narrowed, [1, 3]);
    }

    #[test]
    fn sorts_again_for_an_unknown_or_repeated_row() {
        let mut ranks = Ranks::new();
        cached_sort(&[3, 1], &mut ranks, |&row| row, sort_all);
        let mut sort = |rows: &[u32]| cached_sort(rows, &mut ranks, |&row| row, sort_all);
        assert_eq!(sort(&[3, 1, 2]), [1, 2, 3]);
        assert_eq!(sort(&[3, 1, 2, 3]), [1, 2, 3, 3]);
    }
}
