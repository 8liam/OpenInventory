use super::columns::columns_for;
use super::config::{
    CARD_HEIGHT_WITH_LOCATION, CARD_HEIGHT_WITHOUT_LOCATION, CHECKBOX_CLASS, COUNT, EMPTY_CLASS,
    EMPTY_LABEL, FOOTER_CLASS, GAP, HEADER_CLASS, MIN_HEIGHT_CLASS, OVERSCAN, PADDING,
    SCROLL_CLASS, SELECT_ALL_CLASS, SELECT_ALL_LABEL, SELECT_ALL_TEXT, SORT_CLASS,
};
use super::rows::{GridContext, GridRows};
use super::sort::use_sorted_items;
use crate::components::data_table::FRAME_CLASS;
use crate::components::item_table::ItemSelection;
use crate::components::select::{Select, SelectOption};
use crate::dom::{Guard, controlled_checkbox, observe_resize};
use crate::signals::{depend_on, set_if_new};
use crate::stores::SETTINGS;
use crate::virtual_list::{Spacing, use_virtualizer};
use leptos::html::Div;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::items::item_sort_config::{ITEM_SORT_LABEL, ITEM_SORTS, ItemSort, ItemSortId};
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::plural::format_count;
use std::collections::HashMap;
use std::sync::Arc;

fn sort_option(sort: &ItemSort) -> SelectOption {
    SelectOption {
        id: sort.id.to_string(),
        label: sort.label.to_owned(),
        trigger_label: Some(sort.trigger_label.to_owned()),
        ..SelectOption::default()
    }
}

/// The inner width of `scroller`, 0 until it is on the page.
fn use_width(scroller: NodeRef<Div>) -> Signal<f64> {
    let width = RwSignal::new(0.0);
    Effect::new(move |_| {
        if let Some(element) = scroller.get() {
            let measured = element.clone();
            let measure = move || set_if_new(width, f64::from(measured.client_width()));
            measure();
            observe_resize(&element, measure).until_cleanup();
        }
    });
    width.into()
}

/// The item table's card view: same panel, header strip and footer, with a virtualised card grid.
#[component]
pub fn ItemGrid(
    #[prop(into)] items: Signal<Vec<Arc<ListedItem>>>,
    #[prop(into)] currency: Signal<String>,
    #[prop(default = true)] show_location: bool,
    /// The view scrolls back to the top when this changes.
    #[prop(optional, into)]
    scroll_key: MaybeProp<String>,
    /// Account names by SteamID. When given, cards say which account holds the item.
    #[prop(optional, into)]
    account_names: Option<Signal<HashMap<String, String>>>,
    /// Makes cards selectable.
    #[prop(optional, into)]
    selection: Option<ItemSelection>,
) -> impl IntoView {
    let sort = RwSignal::new(SETTINGS.with_untracked(|settings| settings.default_sort));
    let ordered = use_sorted_items(items, sort.into());
    let scroller = NodeRef::<Div>::new();
    let width = use_width(scroller);
    let columns = Memo::new(move |_| columns_for(width.get()));
    let count = Memo::new(move |_| ordered.read().len());
    let row_count = Memo::new(move |_| count.get().div_ceil(columns.get()));
    let empty = Memo::new(move |_| count.get() == 0);
    let card_height = if show_location {
        CARD_HEIGHT_WITH_LOCATION
    } else {
        CARD_HEIGHT_WITHOUT_LOCATION
    };
    let spacing = Spacing {
        gap: GAP,
        padding_start: PADDING,
        padding_end: PADDING,
        overscan: OVERSCAN,
    };
    let virtualizer = use_virtualizer(
        scroller,
        row_count.into(),
        Signal::stored(card_height),
        spacing,
    );
    Effect::new(move |_| {
        depend_on(&scroll_key);
        if let Some(scroller) = scroller.get() {
            scroller.set_scroll_top(0);
        }
    });

    let selected_count = Memo::new(move |_| {
        let Some(selection) = selection else { return 0 };
        let selected = selection.selected.read();
        if selected.is_empty() {
            return 0;
        }
        let ordered = ordered.read();
        let chosen = ordered
            .iter()
            .filter(|item| selected.contains(item.row_key()));
        chosen.count()
    });
    let any_selected = Memo::new(move |_| selected_count.get() > 0);
    let all_selected =
        Memo::new(move |_| any_selected.get() && selected_count.get() == count.get());
    let select_all = match selection {
        None => view! { <span></span> }.into_any(),
        Some(selection) => {
            let toggle_all =
                move |checked| selection.toggle_all(&ordered.read_untracked(), checked);
            view! {
                <label class=SELECT_ALL_CLASS>
                    <input
                        type="checkbox"
                        checked=all_selected.get_untracked()
                        prop:checked=all_selected
                        prop:indeterminate=move || any_selected.get() && !all_selected.get()
                        on:change=controlled_checkbox(
                            all_selected.into(),
                            Callback::new(toggle_all),
                        )
                        aria-label=SELECT_ALL_LABEL
                        class=CHECKBOX_CLASS
                    />
                    {SELECT_ALL_TEXT}
                </label>
            }
            .into_any()
        }
    };
    let choose_sort = move |id: String| {
        if let Some(id) = ItemSortId::parse(&id) {
            sort.set(id);
        }
    };
    let context = GridContext {
        ordered,
        columns,
        virtualizer,
        scroller,
        selection,
        any_selected,
        active: RwSignal::new(0),
        currency,
        show_location,
        account_names,
        card_height,
    };
    let body = move || {
        if empty.get() {
            view! { <div class=EMPTY_CLASS>{EMPTY_LABEL}</div> }.into_any()
        } else {
            view! { <GridRows context=context /> }.into_any()
        }
    };
    let sort_options: Vec<SelectOption> = ITEM_SORTS.iter().map(sort_option).collect();
    let filled = move || !empty.get();
    view! {
        <div class=cn!(FRAME_CLASS, MIN_HEIGHT_CLASS)>
            <div class=HEADER_CLASS>
                {select_all}
                <Select
                    value=Signal::derive(move || sort.get().to_string())
                    aria_label=ITEM_SORT_LABEL
                    class=SORT_CLASS
                    options=sort_options
                    on_change=choose_sort
                />
            </div>
            <div
                node_ref=scroller
                class=SCROLL_CLASS
                role=move || filled().then_some("grid")
                aria-rowcount=move || filled().then(|| row_count.get())
                aria-colcount=move || filled().then(|| columns.get())
                aria-multiselectable=move || (filled() && selection.is_some()).then_some("true")
            >
                {body}
            </div>
            <div class=FOOTER_CLASS>{move || format_count(count.get(), COUNT)}</div>
        </div>
    }
}
