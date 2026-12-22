use super::config::{
    CELL_CLASS, CHECKBOX_INPUT_CLASS, FIRST_BODY_ROW, KEY_ACTIVATE, KEY_FIRST, KEY_LAST, KEY_NEXT,
    KEY_PAGE_DOWN, KEY_PAGE_UP, KEY_PREVIOUS, NUMERIC_CELL_CLASS, ROW_CHECKED_CLASS, ROW_CLASS,
    ROW_CLICKABLE_CLASS, ROW_INDEX_ATTRIBUTE, SELECT_ROW_LABEL,
};
use super::fitted::FittedColumns;
use super::header::checkbox_class;
use super::state::Rows;
use super::types::{Align, DataTableColumn, DataTableSelection};
use crate::dom::{after_render, aria, focus, px};
use crate::view::keyed;
use crate::virtual_list::Virtualizer;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use oi_core::cn;
use std::sync::Arc;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// One mounted row and its place in the list.
struct MountedRow<R> {
    index: usize,
    key: String,
    row: Arc<R>,
}

impl<R> Clone for MountedRow<R> {
    fn clone(&self) -> Self {
        Self {
            index: self.index,
            key: self.key.clone(),
            row: Arc::clone(&self.row),
        }
    }
}

impl<R> PartialEq for MountedRow<R> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.key == other.key && Arc::ptr_eq(&self.row, &other.row)
    }
}

/// What the rows need from their table.
pub struct RowContext<R: Send + Sync + 'static> {
    pub ordered: Memo<Rows<R>>,
    pub fitted: FittedColumns<DataTableColumn<R>>,
    pub virtualizer: Virtualizer,
    pub row_height: Signal<f64>,
    pub row_key: fn(&R) -> String,
    pub selection: Option<DataTableSelection>,
    pub on_row_click: Option<Callback<Arc<R>>>,
    /// Roving focus: the one row in the tab order.
    pub active: RwSignal<usize>,
}

impl<R: Send + Sync + 'static> Clone for RowContext<R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: Send + Sync + 'static> Copy for RowContext<R> {}

impl<R: Send + Sync + 'static> RowContext<R> {
    fn last_index(self) -> usize {
        self.ordered.read().0.len().saturating_sub(1)
    }

    /// Rows are windowed, so when the active one has scrolled out of the DOM the first mounted
    /// row takes over and Tab still lands in the table.
    fn tabbable_index(self) -> usize {
        let active = self.active.get().min(self.last_index());
        let window = self.virtualizer.window();
        if window.contains(&active) {
            active
        } else {
            window.start
        }
    }

    fn move_focus(self, index: usize) {
        let next = index.min(untrack(|| self.last_index()));
        self.active.set(next);
        self.virtualizer.scroll_to(next);
        after_render(move || {
            let scroller = self.fitted.scroller.get_untracked();
            let selector = format!("[{ROW_INDEX_ATTRIBUTE}=\"{next}\"]");
            let row = scroller.and_then(|scroller| scroller.query_selector(&selector).ok()?);
            if let Some(row) = row.and_then(|row| row.dyn_into::<HtmlElement>().ok()) {
                focus(&row);
            }
        });
    }

    fn activate(self, row: &MountedRow<R>) {
        if let Some(selection) = self.selection {
            selection.on_toggle.run(row.key.clone());
        } else if let Some(on_row_click) = self.on_row_click {
            on_row_click.run(Arc::clone(&row.row));
        }
    }

    fn page_size(self) -> usize {
        let scroller = self.fitted.scroller.get_untracked();
        let height = scroller.map_or(0, |scroller| scroller.client_height());
        // A table is a few dozen rows tall at most, and never shorter than nothing.
        let rows = f64::from(height) / self.row_height.get_untracked();
        (rows as usize).max(1)
    }

    fn on_key_down(self, event: &KeyboardEvent, row: &MountedRow<R>) {
        // Keys from controls inside the row (the checkbox) keep their own behaviour.
        if event.target() != event.current_target() {
            return;
        }
        let index = row.index;
        match event.key().as_str() {
            KEY_NEXT => self.move_focus(index + 1),
            KEY_PREVIOUS => self.move_focus(index.saturating_sub(1)),
            KEY_PAGE_DOWN => self.move_focus(index + self.page_size()),
            KEY_PAGE_UP => self.move_focus(index.saturating_sub(self.page_size())),
            KEY_FIRST => self.move_focus(0),
            KEY_LAST => self.move_focus(untrack(|| self.last_index())),
            key if KEY_ACTIVATE.contains(&key) => self.activate(row),
            _ => return,
        }
        event.prevent_default();
    }
}

/// The mounted rows, inside an element as tall as all of them.
#[component]
pub fn TableRows<R: Send + Sync + 'static>(context: RowContext<R>) -> impl IntoView {
    let RowContext {
        ordered,
        virtualizer,
        row_key,
        ..
    } = context;
    let mounted = Memo::new(move |_| {
        let ordered = ordered.read();
        let rows = virtualizer.window().filter_map(|index| {
            let row = Arc::clone(ordered.0.get(index)?);
            let key = row_key(&row);
            Some(MountedRow { index, key, row })
        });
        rows.collect::<Vec<_>>()
    });
    let tabbable = Memo::new(move |_| context.tabbable_index());
    view! {
        <div style:height=move || px(virtualizer.total_size()) style:position="relative">
            {keyed(
                mounted.into(),
                |_, row| row.key.clone(),
                move |row| view! { <TableRow context=context row=row tabbable=tabbable /> },
            )}
        </div>
    }
}

#[component]
fn TableRow<R: Send + Sync + 'static>(
    context: RowContext<R>,
    row: Signal<MountedRow<R>>,
    tabbable: Memo<usize>,
) -> impl IntoView {
    let RowContext {
        fitted,
        virtualizer,
        selection,
        on_row_click,
        active,
        ..
    } = context;
    let index = Memo::new(move |_| row.read().index);
    let checked = Memo::new(move |_| {
        selection.is_some_and(|selection| selection.selected.read().contains(&row.read().key))
    });
    let clickable = selection.is_some() || on_row_click.is_some();
    let class = move || {
        cn!(
            ROW_CLASS,
            clickable.then_some(ROW_CLICKABLE_CLASS),
            checked.get().then_some(ROW_CHECKED_CLASS),
        )
    };
    let style = move || {
        let index = index.get();
        format!(
            "height: {}; transform: translateY({}); {}",
            px(virtualizer.size(index)),
            px(virtualizer.start(index)),
            fitted.grid_style(),
        )
    };
    let checkbox = selection.map(|selection| {
        let toggle = move |_| selection.on_toggle.run(row.read_untracked().key.clone());
        view! { <RowCheckbox touch=fitted.touch checked=checked on_change=toggle /> }
    });
    view! {
        <div
            role="row"
            aria-rowindex=move || index.get() + FIRST_BODY_ROW
            aria-selected=move || selection.map(|_| aria(checked.get()))
            data-row-index=move || index.get()
            tabindex=move || if index.get() == tabbable.get() { "0" } else { "-1" }
            on:focusin=move |_| active.set(index.get_untracked())
            on:keydown=move |event| context.on_key_down(&event, &row.read_untracked())
            on:click=move |_| context.activate(&row.read_untracked())
            class=class
            style=style
        >
            {checkbox}
            <Cells fitted=fitted row=row />
        </div>
    }
}

#[component]
fn RowCheckbox(
    touch: Signal<bool>,
    checked: Memo<bool>,
    #[prop(into)] on_change: Callback<bool>,
) -> impl IntoView {
    view! {
        <div role="gridcell" class="flex items-center">
            // The row toggles too, so a click must not reach it.
            <label
                class=move || checkbox_class(touch.get())
                on:click=|event| event.stop_propagation()
            >
                <input
                    type="checkbox"
                    checked=checked.get_untracked()
                    prop:checked=checked
                    on:change=crate::dom::controlled_checkbox(checked.into(), on_change)
                    on:click=|event| event.stop_propagation()
                    tabindex="-1"
                    aria-label=SELECT_ROW_LABEL
                    class=CHECKBOX_INPUT_CLASS
                />
            </label>
        </div>
    }
}

/// A row that stays on screen across a search keeps its cells; only its position updates.
#[component]
fn Cells<R: Send + Sync + 'static>(
    fitted: FittedColumns<DataTableColumn<R>>,
    row: Signal<MountedRow<R>>,
) -> impl IntoView {
    let row = Memo::new_with_compare(
        move |_| Arc::clone(&row.read().row),
        |before, now| match (before, now) {
            (Some(before), Some(now)) => !Arc::ptr_eq(before, now),
            _ => true,
        },
    );
    move || {
        let row = row.read();
        let cell = |column: &DataTableColumn<R>| {
            let numeric = (column.align == Align::Right).then_some(NUMERIC_CELL_CLASS);
            view! {
                <div role="gridcell" class=cn!(CELL_CLASS, numeric)>
                    {(column.cell)(&row)}
                </div>
            }
        };
        fitted.with_columns(|columns| columns.iter().map(cell).collect_view())
    }
}
