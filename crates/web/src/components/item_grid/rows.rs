use super::config::{GAP, PADDING, ROW_CLASS};
use crate::components::item_grid_card::ItemGridCard;
use crate::components::item_table::ItemSelection;
use crate::dom::px;
use crate::view::keyed;
use crate::virtual_list::Virtualizer;
use leptos::ev::KeyboardEvent;
use leptos::html::Div;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use std::collections::HashMap;
use std::sync::Arc;

/// What the rows and cards need from their grid.
#[derive(Clone, Copy)]
pub struct GridContext {
    pub ordered: Memo<Vec<Arc<ListedItem>>>,
    pub columns: Memo<usize>,
    pub virtualizer: Virtualizer,
    pub scroller: NodeRef<Div>,
    pub selection: Option<ItemSelection>,
    pub any_selected: Memo<bool>,
    /// Roving focus: the one card in the tab order.
    pub active: RwSignal<usize>,
    pub currency: Signal<String>,
    pub show_location: bool,
    pub account_names: Option<Signal<HashMap<String, String>>>,
    /// The guess for a card that has not been measured.
    pub card_height: f64,
}

/// One mounted card and its place in the list.
#[derive(Clone)]
struct PlacedCard {
    index: usize,
    item: Arc<ListedItem>,
}

impl PartialEq for PlacedCard {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && Arc::ptr_eq(&self.item, &other.item)
    }
}

/// The mounted rows, inside an element as tall as all of them.
#[component]
pub fn GridRows(context: GridContext) -> impl IntoView {
    let virtualizer = context.virtualizer;
    let mounted = Memo::new(move |_| virtualizer.window());
    let tabbable = Memo::new(move |_| context.tabbable_index());
    view! {
        <div style:height=move || px(virtualizer.total_size()) style:position="relative">
            <For
                each=move || mounted.get()
                key=|row| *row
                children=move |row| view! { <GridRow context=context row=row tabbable=tabbable /> }
            />
        </div>
    }
}

#[component]
fn GridRow(context: GridContext, row: usize, tabbable: Memo<usize>) -> impl IntoView {
    let GridContext {
        ordered,
        columns,
        virtualizer,
        ..
    } = context;
    let element = NodeRef::<Div>::new();
    virtualizer.measure_row(element, Signal::stored(row));
    let cards = Memo::new(move |_| {
        let columns = columns.get();
        let ordered = ordered.read();
        let from = row * columns;
        let items = ordered.iter().enumerate().skip(from).take(columns);
        items
            .map(|(index, item)| PlacedCard {
                index,
                item: Arc::clone(item),
            })
            .collect::<Vec<_>>()
    });
    let style = move || {
        format!(
            "transform: translateY({}); grid-template-columns: repeat({}, minmax(0, 1fr)); gap: {}; padding: 0 {}",
            px(virtualizer.start(row)),
            columns.get(),
            px(GAP),
            px(PADDING),
        )
    };
    view! {
        <div
            node_ref=element
            role="row"
            aria-rowindex=row + 1
            data-index=row
            class=ROW_CLASS
            style=style
        >
            {keyed(
                cards.into(),
                |_, card| card.item.row_key().to_owned(),
                move |card| view! { <PlacedItem context=context card=card tabbable=tabbable /> },
            )}
        </div>
    }
}

#[component]
fn PlacedItem(
    context: GridContext,
    card: Signal<PlacedCard>,
    tabbable: Memo<usize>,
) -> impl IntoView {
    let GridContext {
        selection,
        active,
        account_names,
        ..
    } = context;
    let index = Memo::new(move |_| card.read().index);
    let item = Memo::new_with_compare(
        move |_| Arc::clone(&card.read().item),
        |before, now| match (before, now) {
            (Some(before), Some(now)) => !Arc::ptr_eq(before, now),
            _ => true,
        },
    );
    // Its key never changes: a card is told apart by it.
    let key = StoredValue::new(card.read_untracked().item.row_key().to_owned());
    let checked = Memo::new(move |_| {
        selection.is_some_and(|selection| {
            let selected = selection.selected.read();
            key.with_value(|key| selected.contains(key))
        })
    });
    let account_name = Memo::new(move |_| {
        let names = account_names?.read();
        names.get(&item.read().account_id).cloned()
    });
    let toggle = move |()| {
        if let Some(selection) = selection {
            selection.toggle(key.get_value());
        }
    };
    let on_key_down = move |event: KeyboardEvent| {
        key.with_value(|key| context.on_key_down(&event, index.get_untracked(), key));
    };
    view! {
        <ItemGridCard
            item=item
            currency=context.currency
            show_location=context.show_location
            account_name=account_name
            index=index
            selectable=selection.is_some()
            checked=checked
            checkbox_visible=context.any_selected
            tabbable=Memo::new(move |_| index.get() == tabbable.get())
            on_toggle=toggle
            on_focus=move |()| active.set(index.get_untracked())
            on_key_down=on_key_down
        />
    }
}
