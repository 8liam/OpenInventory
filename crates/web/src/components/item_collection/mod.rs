use crate::components::item_grid::ItemGrid;
use crate::components::item_table::{ItemSelection, ItemTable};
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::view_mode::ItemViewMode;
use std::collections::HashMap;
use std::sync::Arc;

/// Items as a table or a card grid; both take the same props, so pages only pick the view.
#[component]
pub fn ItemCollection(
    #[prop(into)] view: Signal<ItemViewMode>,
    #[prop(into)] items: Signal<Vec<Arc<ListedItem>>>,
    #[prop(into)] currency: Signal<String>,
    #[prop(default = true)] show_location: bool,
    #[prop(optional, into)] scroll_key: MaybeProp<String>,
    #[prop(optional, into)] account_names: Option<Signal<HashMap<String, String>>>,
    #[prop(optional, into)] selection: Option<ItemSelection>,
) -> impl IntoView {
    let mode = Memo::new(move |_| view.get());
    move || match mode.get() {
        ItemViewMode::List => view! {
            <ItemTable
                items=items
                currency=currency
                show_location=show_location
                scroll_key=scroll_key
                nostrip:account_names=account_names
                nostrip:selection=selection
            />
        }
        .into_any(),
        ItemViewMode::Grid => view! {
            <ItemGrid
                items=items
                currency=currency
                show_location=show_location
                scroll_key=scroll_key
                nostrip:account_names=account_names
                nostrip:selection=selection
            />
        }
        .into_any(),
    }
}
