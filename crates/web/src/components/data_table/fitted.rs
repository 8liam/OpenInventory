use super::config::{
    COLUMN_GAP, EDGE_PADDING, SELECTION_COLUMN_WIDTH, TOUCH_QUERY, TOUCH_SELECTION_COLUMN_WIDTH,
};
use super::fit::{Fittable, Fitted, column_track, fit_layout};
use crate::dom::{px, use_media_query, use_scroll_area};
use leptos::html::Div;
use leptos::prelude::*;

/// See `use_fitted_columns`.
pub struct FittedColumns<C: Send + Sync + 'static> {
    /// Attach to the element the rows scroll in.
    pub scroller: NodeRef<Div>,
    pub touch: Signal<bool>,
    fitted: Memo<Fitted<C>>,
    pub compact: Memo<bool>,
    /// The grid template the header, the rows and the skeleton share.
    pub template: Memo<String>,
    pub gutter: Memo<f64>,
}

impl<C: Send + Sync + 'static> Clone for FittedColumns<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: Send + Sync + 'static> Copy for FittedColumns<C> {}

/// The columns that fit the table's own scroll area and their shared grid template. The header
/// pads its right edge by `gutter` so it lines up with rows beside a scrollbar.
pub fn use_fitted_columns<C>(
    columns: Signal<Vec<C>>,
    compact_columns: Signal<Option<Vec<C>>>,
    selectable: bool,
) -> FittedColumns<C>
where
    C: Fittable + PartialEq + Send + Sync + 'static,
{
    let scroller = NodeRef::new();
    let area = use_scroll_area(scroller);
    let touch = use_media_query(TOUCH_QUERY);
    let leading = move || {
        let width = if touch.get() {
            TOUCH_SELECTION_COLUMN_WIDTH
        } else {
            SELECTION_COLUMN_WIDTH
        };
        selectable.then_some(width)
    };
    let fitted = Memo::new(move |_| {
        let available = area.get().map(|area| area.width);
        let compact = compact_columns.read();
        let leading = leading();
        fit_layout(
            &columns.read(),
            compact.as_deref(),
            available,
            leading.as_slice(),
        )
    });
    let template = Memo::new(move |_| {
        let fitted = fitted.read();
        let columns = fitted
            .columns
            .iter()
            .map(|column| column_track(column.track()));
        let tracks: Vec<String> = leading().map(px).into_iter().chain(columns).collect();
        tracks.join(" ")
    });
    FittedColumns {
        scroller,
        touch,
        fitted,
        compact: Memo::new(move |_| fitted.read().compact),
        template,
        gutter: Memo::new(move |_| area.get().map_or(0.0, |area| area.gutter)),
    }
}

impl<C: Clone + Send + Sync + 'static> FittedColumns<C> {
    pub fn columns(self) -> Vec<C> {
        self.fitted.read().columns.clone()
    }

    /// Runs `read` on the columns without copying them.
    pub fn with_columns<T>(self, read: impl FnOnce(&[C]) -> T) -> T {
        self.fitted.with(|fitted| read(&fitted.columns))
    }

    /// The header's style. Rows sit inside the scroll area, so the header steps in by the
    /// scrollbar to line up.
    pub fn header_style(self) -> String {
        format!(
            "{}; padding-left: {}; padding-right: {}",
            self.grid_style(),
            px(EDGE_PADDING),
            px(EDGE_PADDING + self.gutter.get()),
        )
    }

    pub fn grid_style(self) -> String {
        format!(
            "grid-template-columns: {}; column-gap: {}",
            self.template.read(),
            px(COLUMN_GAP)
        )
    }
}
