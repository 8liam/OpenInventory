use super::config::{
    CHECK_CLASS, CLOSE_KEY, COMMIT_KEY, DETAIL_CLASS, EMPTY_CLASS, END_KEY, HINT_CLASS, HOME_KEY,
    ICON_SIZE, LEAVE_KEY, LIST_CLASS, NEXT_KEY, NO_MATCHES, OPTION_ACTIVE_CLASS, OPTION_CLASS,
    OPTION_DISABLED_CLASS, OPTION_SELECTED_CLASS, POPOVER_CLASS, PREVIOUS_KEY, SEARCH_ICON_CLASS,
    SEARCH_INPUT_CLASS, SEARCH_PLACEHOLDER, SEARCH_ROW_CLASS,
};
use super::state::{SelectOption, SelectState};
use crate::dom::{Id, after_render, aria, controlled_input, focus, px};
use crate::icons::{self, Icon};
use crate::signals::set_if_new;
use crate::view::Slot;
use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use oi_core::cn;
use web_sys::{ScrollIntoViewOptions, ScrollLogicalPosition};

/// The open list, with its search box when there are many options. Mounted only while open.
#[component]
pub fn SelectList(state: SelectState, id: Id, label: Signal<String>) -> impl IntoView {
    let SelectState {
        placement,
        query,
        highlight,
        visible,
        ..
    } = state;
    let list_id = move || format!("{id}-list");
    let search = NodeRef::<html::Input>::new();
    let list = NodeRef::<html::Ul>::new();
    let searchable = Memo::new(move |_| state.searchable());
    let active_row = Memo::new(move |_| {
        let row = format!("{id}-{}", highlight.get());
        (!visible.read().is_empty()).then_some(row)
    });

    Effect::new(move |_| {
        if searchable.get() {
            if let Some(search) = search.get() {
                focus(&search);
            }
        } else if let Some(list) = list.get() {
            focus(&list);
        }
    });
    Effect::new(move |_| {
        if let Some(row) = active_row.get() {
            after_render(move || scroll_into_view(&row));
        }
    });

    let on_search = Callback::new(move |text| {
        query.set(text);
        highlight.set(0);
    });
    let search_row = move || {
        searchable.get().then(|| {
            view! {
                <div class=SEARCH_ROW_CLASS>
                    <Icon icon=&icons::SEARCH size=ICON_SIZE class=SEARCH_ICON_CLASS />
                    <input
                        node_ref=search
                        value=move || query.get()
                        prop:value=query
                        on:input=controlled_input(query.into(), on_search)
                        placeholder=SEARCH_PLACEHOLDER
                        aria-label=SEARCH_PLACEHOLDER
                        aria-controls=list_id
                        aria-activedescendant=active_row
                        class=SEARCH_INPUT_CLASS
                    />
                </div>
            }
        })
    };
    let rows = move || {
        let options = visible.get();
        if options.is_empty() {
            return view! { <li class=EMPTY_CLASS>{NO_MATCHES}</li> }.into_any();
        }
        let rows = options.into_iter().enumerate().map(|(index, option)| {
            let row_id = format!("{id}-{index}");
            view! { <Row state=state id=row_id index=index option=option /> }
        });
        rows.collect_view().into_any()
    };
    view! {
        <div
            style=move || placement.read().map(|placement| placement.css())
            // Focusable, so a click on the search row's padding keeps focus inside instead of closing.
            tabindex="-1"
            class=POPOVER_CLASS
            on:keydown=move |event| on_key_down(state, &event)
        >
            {search_row}
            <ul
                node_ref=list
                id=list_id
                role="listbox"
                tabindex=move || if searchable.get() { "-1" } else { "0" }
                aria-label=move || label.get()
                aria-activedescendant=active_row
                style:max-height=move || {
                    placement.read().map(|placement| px(placement.max_height))
                }
                class=LIST_CLASS
            >
                {rows}
            </ul>
        </div>
    }
}

#[component]
fn Row(state: SelectState, id: String, index: usize, option: SelectOption) -> impl IntoView {
    let SelectOption {
        id: value,
        label,
        detail,
        hint,
        leading,
        disabled,
        ..
    } = option;
    let selected = Memo::new(move |_| *state.value.read() == value);
    let active = Memo::new(move |_| state.highlight.get() == index);
    let class = move || {
        cn!(
            OPTION_CLASS,
            active.get().then_some(OPTION_ACTIVE_CLASS),
            selected.get().then_some(OPTION_SELECTED_CLASS),
            (disabled == Some(true)).then_some(OPTION_DISABLED_CLASS),
        )
    };
    let filled = |text: Option<String>| text.filter(|text| !text.is_empty());
    view! {
        <li
            id=id
            role="option"
            aria-selected=move || aria(selected.get())
            aria-disabled=disabled.map(aria)
            class=class
            on:mousemove=move |_| set_if_new(state.highlight, index)
            on:click=move |_| state.choose(index)
        >
            <Icon
                icon=&icons::CHECK
                size=ICON_SIZE
                class=move || cn!(CHECK_CLASS, (!selected.get()).then_some("invisible"))
            />
            {leading.as_ref().map(Slot::render)}
            <span class="min-w-0 flex-1">
                <span class="block truncate">{label}</span>
                {filled(hint).map(|hint| view! { <span class=HINT_CLASS>{hint}</span> })}
            </span>
            {filled(detail).map(|detail| view! { <span class=DETAIL_CLASS>{detail}</span> })}
        </li>
    }
}

fn on_key_down(state: SelectState, event: &KeyboardEvent) {
    let last = state.visible.read_untracked().len().saturating_sub(1);
    let current = state.highlight.get_untracked();
    let move_to = |index| set_if_new(state.highlight, index);
    match event.key().as_str() {
        // Tab keeps its default move; the list just closes so it never floats over the next control.
        LEAVE_KEY => return state.hide(false),
        NEXT_KEY => move_to(last.min(current + 1)),
        PREVIOUS_KEY => move_to(current.saturating_sub(1)),
        HOME_KEY => move_to(0),
        END_KEY => move_to(last),
        COMMIT_KEY => state.choose(current),
        CLOSE_KEY => state.hide(true),
        _ => return,
    }
    event.prevent_default();
}

fn scroll_into_view(id: &str) {
    if let Some(row) = document().get_element_by_id(id) {
        let options = ScrollIntoViewOptions::new();
        options.set_block(ScrollLogicalPosition::Nearest);
        row.scroll_into_view_with_scroll_into_view_options(&options);
    }
}
