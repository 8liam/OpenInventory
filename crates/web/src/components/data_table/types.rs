use leptos::prelude::{AnyView, Callback, IntoAny, IntoView, Signal};
use std::collections::HashSet;
use std::sync::Arc;

/// The sizing half of a column, shared by the table and its skeleton.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    /// CSS grid track, e.g. "2fr" or "120px".
    pub width: &'static str,
    /// Floor in px: the track never shrinks below it, so values like prices never clip.
    pub min_width: Option<f64>,
    /// Set on optional columns; when the minimums don't fit, the lowest priority hides first.
    pub hide_priority: Option<u32>,
}

impl Track {
    pub const fn new(width: &'static str) -> Self {
        Self {
            width,
            min_width: None,
            hide_priority: None,
        }
    }

    pub const fn min(self, px: f64) -> Self {
        Self {
            min_width: Some(px),
            ..self
        }
    }

    pub const fn optional(self, hide_priority: u32) -> Self {
        Self {
            hide_priority: Some(hide_priority),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortState {
    pub column_id: &'static str,
    pub direction: SortDirection,
}

/// A row's sort key; `Missing` (no price, no float) always sorts last.
#[derive(Clone, Debug, PartialEq)]
pub enum SortValue<Text = String> {
    Text(Text),
    Number(f64),
    Missing,
}

impl From<Option<f64>> for SortValue {
    fn from(value: Option<f64>) -> Self {
        value.map_or(Self::Missing, Self::Number)
    }
}

impl From<f64> for SortValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<String> for SortValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

/// Draws a row's cell in one column.
pub type Cell<R> = Arc<dyn Fn(&Arc<R>) -> AnyView + Send + Sync>;
pub type SortKey<R> = Arc<dyn Fn(&R) -> SortValue + Send + Sync>;

/// One column. Built up from `new`, so a page lists only what differs from the default.
pub struct DataTableColumn<R> {
    pub id: &'static str,
    pub header: &'static str,
    /// The header is there for assistive tech but not on screen, when another control already
    /// labels the column.
    pub hide_header: bool,
    pub align: Align,
    pub track: Track,
    /// Without one the column can't be sorted.
    pub sort_value: Option<SortKey<R>>,
    pub cell: Cell<R>,
}

impl<R> DataTableColumn<R> {
    pub fn new<V: IntoView + 'static>(
        id: &'static str,
        header: &'static str,
        track: Track,
        cell: impl Fn(&Arc<R>) -> V + Send + Sync + 'static,
    ) -> Self {
        Self {
            id,
            header,
            hide_header: false,
            align: Align::Left,
            track,
            sort_value: None,
            cell: Arc::new(move |row| cell(row).into_any()),
        }
    }

    pub fn right(mut self) -> Self {
        self.align = Align::Right;
        self
    }

    pub fn hide_header(mut self) -> Self {
        self.hide_header = true;
        self
    }

    pub fn sorted_by<V: Into<SortValue>>(
        mut self,
        value: impl Fn(&R) -> V + Send + Sync + 'static,
    ) -> Self {
        self.sort_value = Some(Arc::new(move |row| value(row).into()));
        self
    }
}

// Derived versions would ask the same of `R`, which only appears behind an `Arc`.
impl<R> Clone for DataTableColumn<R> {
    fn clone(&self) -> Self {
        Self {
            sort_value: self.sort_value.clone(),
            cell: Arc::clone(&self.cell),
            ..*self
        }
    }
}

impl<R> PartialEq for DataTableColumn<R> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && Arc::ptr_eq(&self.cell, &other.cell)
    }
}

/// One entry of the compact layout's sort menu: a column (shown or not) and a direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortOption {
    pub id: &'static str,
    pub label: &'static str,
    pub trigger_label: Option<&'static str>,
    pub sort: SortState,
}

/// What the table switches to when its own width can't fit the required columns: fewer, denser
/// columns, taller rows, and a sort menu standing in for the headers that went away.
pub struct DataTableCompact<R> {
    pub columns: Vec<DataTableColumn<R>>,
    pub row_height: f64,
    /// Fills the first header cell; should cover every sort the compact headers can produce.
    pub sort_options: &'static [SortOption],
    pub sort_label: &'static str,
}

impl<R> Clone for DataTableCompact<R> {
    fn clone(&self) -> Self {
        Self {
            columns: self.columns.clone(),
            ..*self
        }
    }
}

#[derive(Clone, Copy)]
pub struct DataTableSelection {
    /// Keys of the selected rows.
    pub selected: Signal<HashSet<String>>,
    pub on_toggle: Callback<String>,
    /// Checks or clears every currently listed row.
    pub on_toggle_all: Callback<bool>,
}
