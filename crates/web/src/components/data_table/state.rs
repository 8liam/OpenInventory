//! Which sort is in force, and the rows in that order.

use super::fitted::FittedColumns;
use super::sort::{Ranks, cached_sort, compare_sort_values};
use super::types::{
    DataTableColumn, DataTableCompact, SortDirection, SortKey, SortOption, SortState, SortValue,
};
use js_sys::{Function, Intl::Collator, JsString};
use leptos::prelude::*;
use std::cmp::Ordering;
use std::sync::Arc;
use wasm_bindgen::JsValue;

/// Rows compared by identity, so a list handed on unchanged updates nothing.
pub struct Rows<R>(pub Arc<Vec<Arc<R>>>);

impl<R> Clone for Rows<R> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<R> PartialEq for Rows<R> {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
            && self.0.iter().zip(&*other.0).all(|(a, b)| Arc::ptr_eq(a, b))
    }
}

/// What the header and the rows share about sorting.
pub struct TableSort<R: Send + Sync + 'static> {
    chosen: RwSignal<Option<SortState>>,
    pub active: Memo<Option<SortState>>,
    pub ordered: Memo<Rows<R>>,
}

impl<R: Send + Sync + 'static> Clone for TableSort<R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: Send + Sync + 'static> Copy for TableSort<R> {}

/// The sort key of a column of either layout, so a sort outlives the column it came from.
fn sort_key<R>(
    id: &str,
    columns: &[DataTableColumn<R>],
    compact: Option<&DataTableCompact<R>>,
) -> Option<SortKey<R>> {
    let compact = compact.map_or(&[][..], |compact| &compact.columns);
    let mut keyed = columns.iter().chain(compact);
    keyed.find_map(|column| column.sort_value.clone().filter(|_| column.id == id))
}

/// A column's sort key and the direction, compared by which key it is.
struct ColumnOrder<R>(SortKey<R>, SortDirection);

impl<R> PartialEq for ColumnOrder<R> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) && self.1 == other.1
    }
}

/// The places of the last full sort by `by`. It keeps the rows it ranked: they are told apart by
/// address, and that of a dropped row could be given to a new one.
pub struct LastSort<By, R> {
    by: By,
    ranks: Ranks<usize>,
    ranked: Vec<Arc<R>>,
}

/// `sort_all(by, rows)`, without sorting again while the list only gets narrower.
pub fn sort_kept<By, R>(
    last: StoredValue<Option<LastSort<By, R>>>,
    by: By,
    rows: &[Arc<R>],
    sort_all: impl FnOnce(&By, &[Arc<R>]) -> Vec<Arc<R>>,
) -> Vec<Arc<R>>
where
    By: PartialEq + Send + Sync + 'static,
    R: Send + Sync + 'static,
{
    let kept = last.try_update_value(Option::take).flatten();
    let kept = kept.filter(|last| last.by == by);
    let (mut ranks, mut ranked) = kept.map_or_else(
        || (Ranks::new(), Vec::new()),
        |last| (last.ranks, last.ranked),
    );
    let sorted = cached_sort(
        rows,
        &mut ranks,
        |row| Arc::as_ptr(row).addr(),
        |rows| {
            ranked = sort_all(&by, rows);
            ranked.clone()
        },
    );
    last.set_value(Some(LastSort { by, ranks, ranked }));
    sorted
}

pub fn use_table_sort<R: Send + Sync + 'static>(
    rows: Signal<Vec<Arc<R>>>,
    columns: Signal<Vec<DataTableColumn<R>>>,
    compact: StoredValue<Option<DataTableCompact<R>>>,
    fitted: FittedColumns<DataTableColumn<R>>,
    initial: Option<SortState>,
) -> TableSort<R> {
    let chosen = RwSignal::new(initial);
    // The compact menu replaces the first column's header; every other header sorts by click.
    let shows = move |sort: &SortState| {
        let is_compact = fitted.compact.get();
        let sortable = |column: &DataTableColumn<R>| {
            column.id == sort.column_id && column.sort_value.is_some()
        };
        let by_header = fitted
            .with_columns(|columns| columns.iter().skip(usize::from(is_compact)).any(sortable));
        by_header
            || compact.with_value(|compact| {
                compact
                    .as_ref()
                    .filter(|_| is_compact)
                    .is_some_and(|compact| {
                        let listed = |option: &SortOption| option.sort == *sort;
                        compact.sort_options.iter().any(listed)
                            && sort_key(sort.column_id, &columns.read(), Some(compact)).is_some()
                    })
            })
    };
    // A sort this layout can't show (its column hid) gives way to the default until it can.
    let active = Memo::new(move |_| chosen.get().filter(shows).or(initial));

    let sorter = StoredValue::new(None);
    let ordered = Memo::new(move |_| {
        let rows = rows.get();
        let by = active.get().and_then(|sort| {
            let columns = columns.read();
            let key = compact
                .with_value(|compact| sort_key(sort.column_id, &columns, compact.as_ref()))?;
            Some(ColumnOrder(key, sort.direction))
        });
        let Some(by) = by else {
            return Rows(Arc::new(rows));
        };
        Rows(Arc::new(sort_kept(sorter, by, &rows, |by, rows| {
            sort_rows(rows, &by.0, by.1)
        })))
    });
    TableSort {
        chosen,
        active,
        ordered,
    }
}

impl<R: Send + Sync + 'static> TableSort<R> {
    pub fn choose(self, sort: SortState) {
        self.chosen.set(Some(sort));
    }

    /// Descending first, then back and forth.
    pub fn toggle(self, column_id: &'static str) {
        let active = self.active.get_untracked();
        let was = active.filter(|sort| sort.column_id == column_id);
        let direction = match was.map(|sort| sort.direction) {
            Some(SortDirection::Desc) => SortDirection::Asc,
            Some(SortDirection::Asc) | None => SortDirection::Desc,
        };
        self.choose(SortState {
            column_id,
            direction,
        });
    }
}

/// Same order as `localeCompare` with no arguments, without setting up a collator per call.
fn text_order(compare: &Function, a: &JsString, b: &JsString) -> Ordering {
    let order = compare.call2(&JsValue::UNDEFINED, a, b).ok();
    let order = order.and_then(|order| order.as_f64()).unwrap_or(0.0);
    order.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
}

/// The rows by `key`, equal ones in the order they came in and missing keys last.
pub fn sort_rows<R>(rows: &[Arc<R>], key: &SortKey<R>, direction: SortDirection) -> Vec<Arc<R>> {
    let compare = Collator::default().compare();
    let mut keyed: Vec<(SortValue<JsString>, &Arc<R>)> = rows
        .iter()
        .map(|row| {
            // Handed to JavaScript once here, not at every comparison.
            let key = match key(row) {
                SortValue::Text(text) => SortValue::Text(JsString::from(text)),
                SortValue::Number(number) => SortValue::Number(number),
                SortValue::Missing => SortValue::Missing,
            };
            (key, row)
        })
        .collect();
    keyed.sort_by(|(a, _), (b, _)| {
        compare_sort_values(a, b, direction, |a, b| text_order(&compare, a, b))
    });
    keyed.into_iter().map(|(_, row)| Arc::clone(row)).collect()
}
