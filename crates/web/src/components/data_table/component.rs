use super::config::{
    EMPTY_CLASS, EMPTY_LABEL, FOOTER_CLASS, FRAME_CLASS, OVERSCAN, ROW_COUNT, ROW_HEIGHT,
    SCROLL_CLASS,
};
use super::fitted::use_fitted_columns;
use super::header::TableHeader;
use super::rows::{RowContext, TableRows};
use super::state::use_table_sort;
use super::types::{DataTableColumn, DataTableCompact, DataTableSelection, SortState};
use crate::signals::depend_on;
use crate::virtual_list::{Spacing, use_virtualizer};
use leptos::prelude::*;
use oi_core::utils::plural::format_count;
use std::sync::Arc;

/// Sorting orders row references and rows are windowed, so a 12k-row table only ever mounts ~30
/// DOM rows and never copies the row objects.
#[component]
pub fn DataTable<R: Send + Sync + 'static>(
    /// Rows are told apart by their `Arc`: hand on the same one while a row has not changed.
    #[prop(into)]
    rows: Signal<Vec<Arc<R>>>,
    /// The full layout. Sorting may use any column here or in `compact`, rendered or not, but a
    /// sort the current layout can't show falls back to `initial_sort`.
    #[prop(into)]
    columns: Signal<Vec<DataTableColumn<R>>>,
    #[prop(optional, into)] compact: Option<DataTableCompact<R>>,
    row_key: fn(&R) -> String,
    #[prop(optional, into)] on_row_click: Option<Callback<Arc<R>>>,
    #[prop(default = ROW_HEIGHT)] row_height: f64,
    /// Adds a checkbox column; clicking a row also toggles it.
    #[prop(optional, into)]
    selection: Option<DataTableSelection>,
    #[prop(optional, into)] initial_sort: Option<SortState>,
    /// The view scrolls back to the top when this changes.
    #[prop(optional, into)]
    scroll_key: MaybeProp<String>,
) -> impl IntoView {
    let compact_columns = Signal::stored(compact.as_ref().map(|compact| compact.columns.clone()));
    let compact_height = compact
        .as_ref()
        .map_or(row_height, |compact| compact.row_height);
    let compact = StoredValue::new(compact);
    // Optional columns hide, then the compact set takes over, as the table's own width shrinks.
    let fitted = use_fitted_columns(columns, compact_columns, selection.is_some());
    let sort = use_table_sort(rows, columns, compact, fitted, initial_sort);
    let ordered = sort.ordered;

    let count = Memo::new(move |_| ordered.read().0.len());
    let empty = Memo::new(move |_| count.get() == 0);
    let height = Signal::derive(move || {
        if fitted.compact.get() {
            compact_height
        } else {
            row_height
        }
    });
    let spacing = Spacing {
        overscan: OVERSCAN,
        ..Spacing::default()
    };
    let virtualizer = use_virtualizer(fitted.scroller, count.into(), height, spacing);

    Effect::new(move |_| {
        depend_on(&scroll_key);
        if let Some(scroller) = fitted.scroller.get() {
            scroller.set_scroll_top(0);
        }
    });

    let selected = Memo::new(move |_| {
        let Some(selection) = selection else {
            return (0, false);
        };
        let selected = selection.selected.read();
        if selected.is_empty() {
            return (0, false);
        }
        let rows = rows.read();
        let chosen = rows
            .iter()
            .filter(|row| selected.contains(&row_key(row)))
            .count();
        (chosen, chosen > 0 && chosen == rows.len())
    });
    let context = RowContext {
        ordered,
        fitted,
        virtualizer,
        row_height: height,
        row_key,
        selection,
        on_row_click,
        active: RwSignal::new(0),
    };
    let body = move || {
        if empty.get() {
            view! { <div class=EMPTY_CLASS>{EMPTY_LABEL}</div> }.into_any()
        } else {
            view! { <TableRows context=context /> }.into_any()
        }
    };
    view! {
        <div
            role="grid"
            aria-rowcount=move || count.get() + 1
            aria-multiselectable=selection.map(|_| "true")
            class=FRAME_CLASS
        >
            <TableHeader
                fitted=fitted
                sort=sort
                compact=compact
                selection=selection
                selected=selected
            />
            // A rowgroup may only hold rows, so the empty message sits in a plain container.
            <div
                node_ref=fitted.scroller
                class=SCROLL_CLASS
                role=move || (!empty.get()).then_some("rowgroup")
            >
                {body}
            </div>
            <div class=FOOTER_CLASS>{move || format_count(rows.read().len(), ROW_COUNT)}</div>
        </div>
    }
}
