use super::fit::Track;
use gpui::{AnyElement, App, Pixels, Window};
use oi_core::items::item_sort_config::SortDirection;
use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;

/// What a column sorts by. Missing values go last in both directions.
#[derive(Clone, Debug, PartialEq)]
pub enum SortValue<'a> {
    Text(Cow<'a, str>),
    Number(f64),
    Missing,
}

impl<'a> From<&'a str> for SortValue<'a> {
    fn from(text: &'a str) -> Self {
        Self::Text(Cow::Borrowed(text))
    }
}

impl From<Option<f64>> for SortValue<'_> {
    fn from(number: Option<f64>) -> Self {
        number.map_or(Self::Missing, Self::Number)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub column: &'static str,
    pub direction: SortDirection,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    /// For numbers: monospaced digits against the right edge.
    Right,
}

type SortValueOf<R> = Rc<dyn for<'a> Fn(&'a R) -> SortValue<'a>>;
/// Gets the width of the cell too, for content that depends on it.
type CellOf<R> = Rc<dyn Fn(&Arc<R>, Pixels, &mut Window, &mut App) -> AnyElement>;

pub struct Column<R> {
    pub id: &'static str,
    pub header: &'static str,
    /// Keeps the header for screen readers only.
    pub hide_header: bool,
    pub track: Track,
    pub align: Align,
    pub sort_value: Option<SortValueOf<R>>,
    pub cell: CellOf<R>,
}

// Derived, it would ask for `R: Clone`.
impl<R> Clone for Column<R> {
    fn clone(&self) -> Self {
        Self {
            sort_value: self.sort_value.clone(),
            cell: Rc::clone(&self.cell),
            ..*self
        }
    }
}

impl<R> Column<R> {
    pub fn new<E: gpui::IntoElement>(
        id: &'static str,
        header: &'static str,
        track: Track,
        cell: impl Fn(&Arc<R>, Pixels, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id,
            header,
            hide_header: false,
            track,
            align: Align::Left,
            sort_value: None,
            cell: Rc::new(move |row, width, window, cx| {
                cell(row, width, window, cx).into_any_element()
            }),
        }
    }

    pub fn right(mut self) -> Self {
        self.align = Align::Right;
        self
    }

    pub fn hidden_header(mut self) -> Self {
        self.hide_header = true;
        self
    }

    pub fn sorted_by(mut self, value: impl for<'a> Fn(&'a R) -> SortValue<'a> + 'static) -> Self {
        self.sort_value = Some(Rc::new(value));
        self
    }
}

/// An entry of the sort menu that stands in for the headers of a compact table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortOption {
    pub id: &'static str,
    pub label: &'static str,
    /// Shorter words for the closed menu.
    pub trigger_label: &'static str,
    pub sort: Sort,
}

/// The layout for a table too narrow for its required columns. A menu takes the place of the first
/// column's header.
pub struct Compact<R> {
    pub columns: Vec<Column<R>>,
    pub row_height: f32,
    pub sort_options: Vec<SortOption>,
    pub sort_label: &'static str,
}

/// What a table shows. The columns may change later, for example with the currency.
pub struct Columns<R> {
    pub full: Vec<Column<R>>,
    pub compact: Option<Compact<R>>,
}

impl<R> Columns<R> {
    /// How to sort by `id`. Both layouts are asked, so a sort outlives the column it came from.
    pub(super) fn sort_value(&self, id: &str) -> Option<&SortValueOf<R>> {
        let compact = self.compact.iter().flat_map(|compact| &compact.columns);
        let mut all = self.full.iter().chain(compact);
        all.find_map(|column| column.sort_value.as_ref().filter(|_| column.id == id))
    }
}
