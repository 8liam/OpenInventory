use super::columns::{ColumnContext, compact_layout, wide_columns};
use super::config::{INITIAL_SORT, WIDE_ROW_HEIGHT};
use super::selection::ItemSelection;
use crate::components::data_table::{DataTable, DataTableSelection};
use crate::signals::depend_on;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use std::collections::HashMap;
use std::sync::Arc;

/// Items as a sortable, selectable table. The table picks its layout from its own width: every
/// column where there is room, or (in a side pane or on a phone) the compact item + price rows
/// with a sort menu for the columns that went away.
#[component]
pub fn ItemTable(
    #[prop(into)] items: Signal<Vec<Arc<ListedItem>>>,
    #[prop(into)] currency: Signal<String>,
    #[prop(default = true)] show_location: bool,
    /// The view scrolls back to the top when this changes.
    #[prop(optional, into)]
    scroll_key: MaybeProp<String>,
    /// Account names by SteamID. When given, rows show which account holds each item.
    #[prop(optional, into)]
    account_names: Option<Signal<HashMap<String, String>>>,
    /// Makes rows selectable.
    #[prop(optional, into)]
    selection: Option<ItemSelection>,
) -> impl IntoView {
    let context = ColumnContext {
        currency,
        show_location,
        account_names,
    };
    // New columns only for new names: the Account column sorts by them.
    let columns = Memo::new(move |_| {
        if let Some(names) = account_names {
            depend_on(&names);
        }
        wide_columns(context)
    });
    let selection = selection.map(|selection| DataTableSelection {
        selected: selection.selected,
        on_toggle: Callback::new(move |key| selection.toggle(key)),
        on_toggle_all: Callback::new(move |checked| {
            selection.toggle_all(&items.read_untracked(), checked);
        }),
    });
    view! {
        <DataTable
            rows=items
            columns=columns
            compact=compact_layout(context)
            row_key=|item: &ListedItem| item.row_key().to_owned()
            row_height=WIDE_ROW_HEIGHT
            initial_sort=INITIAL_SORT
            nostrip:selection=selection
            scroll_key=scroll_key
        />
    }
}
