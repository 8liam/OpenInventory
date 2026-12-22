use super::sort::Sorter;
use super::types::{Sort, SortValue};
use std::sync::Arc;

/// A table's rows, and the order they are shown in. The order is worked out when it is asked for
/// after the rows or the sort have changed, and is kept until they change again.
pub struct Order<R> {
    rows: Vec<Arc<R>>,
    ordered: Vec<Arc<R>>,
    /// The sort `ordered` is in; `None` when it is out of date.
    ordered_by: Option<Option<Sort>>,
    sorter: Sorter<R>,
    /// The sort whose places `sorter` remembers.
    sorter_for: Option<Sort>,
}

impl<R> Default for Order<R> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            ordered: Vec::new(),
            ordered_by: None,
            sorter: Sorter::default(),
            sorter_for: None,
        }
    }
}

impl<R> Order<R> {
    pub fn rows(&self) -> &[Arc<R>] {
        &self.rows
    }

    /// The rows as they were last put in order.
    pub fn ordered(&self) -> &[Arc<R>] {
        &self.ordered
    }

    pub fn set_rows(&mut self, rows: Vec<Arc<R>>) {
        self.rows = rows;
        self.ordered_by = None;
    }

    /// For columns that sort by something else than before.
    pub fn forget(&mut self) {
        self.sorter.forget();
        self.ordered_by = None;
    }

    /// Puts the rows in the order of `sort`, by what `value` says of each. Says whether it had
    /// anything to do.
    pub fn put_in(
        &mut self,
        sort: Option<Sort>,
        value: Option<&dyn for<'a> Fn(&'a R) -> SortValue<'a>>,
    ) -> bool {
        if self.ordered_by == Some(sort) {
            return false;
        }
        if self.sorter_for != sort {
            self.sorter.forget();
            self.sorter_for = sort;
        }
        self.ordered = match (sort, value) {
            (Some(sort), Some(value)) => self.sorter.sort(&self.rows, value, sort.direction),
            _ => self.rows.clone(),
        };
        self.ordered_by = Some(sort);
        true
    }
}
