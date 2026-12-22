use super::config::{
    CHECKBOX_CLASS, CHECKBOX_INPUT_CLASS, HEADER_CLASS, PLAIN_HEADER_CLASS, RIGHT_ALIGNED_CLASS,
    SELECT_ALL_LABEL, SORT_BUTTON_CLASS, SORT_ICON_SIZE, SORT_SELECT_CLASS, TOUCH_CHECKBOX_CLASS,
};
use super::fitted::FittedColumns;
use super::state::TableSort;
use super::types::{
    Align, DataTableColumn, DataTableCompact, DataTableSelection, SortDirection, SortOption,
};
use crate::components::select::{Select, SelectOption};
use crate::dom::controlled_checkbox;
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::cn;

pub const fn checkbox_class(touch: bool) -> &'static str {
    if touch {
        TOUCH_CHECKBOX_CLASS
    } else {
        CHECKBOX_CLASS
    }
}

#[component]
pub fn TableHeader<R: Send + Sync + 'static>(
    fitted: FittedColumns<DataTableColumn<R>>,
    sort: TableSort<R>,
    compact: StoredValue<Option<DataTableCompact<R>>>,
    selection: Option<DataTableSelection>,
    /// How many of the listed rows are selected, and whether all are.
    selected: Memo<(usize, bool)>,
) -> impl IntoView {
    let select_all = selection.map(|selection| {
        let all = Memo::new(move |_| selected.get().1);
        let some = Memo::new(move |_| {
            let (count, all) = selected.get();
            count > 0 && !all
        });
        view! {
            <div role="columnheader" class="flex">
                <label class=move || checkbox_class(fitted.touch.get())>
                    <input
                        type="checkbox"
                        checked=all.get_untracked()
                        prop:checked=all
                        prop:indeterminate=some
                        on:change=controlled_checkbox(all.into(), selection.on_toggle_all)
                        aria-label=SELECT_ALL_LABEL
                        class=CHECKBOX_INPUT_CLASS
                    />
                </label>
            </div>
        }
    });
    let headers = move || {
        let is_compact = fitted.compact.get();
        let columns = fitted.columns().into_iter().enumerate();
        let header = |(index, column): (usize, DataTableColumn<R>)| {
            let menu = compact.with_value(|compact| {
                let compact = compact.as_ref().filter(|_| is_compact && index == 0)?;
                Some((compact.sort_label, compact.sort_options))
            });
            match menu {
                Some((label, options)) => sort_menu(sort, column.header, label, options).into_any(),
                None => column_header(sort, column).into_any(),
            }
        };
        columns.map(header).collect_view()
    };
    view! {
        <div
            role="row"
            aria-rowindex="1"
            class=HEADER_CLASS
            style=move || fitted.header_style()
        >
            {select_all}
            {headers}
        </div>
    }
}

/// The first header of the compact layout: a menu of every sort.
fn sort_menu<R: Send + Sync + 'static>(
    sort: TableSort<R>,
    header: &'static str,
    label: &'static str,
    options: &'static [SortOption],
) -> impl IntoView {
    let listed: Vec<SelectOption> = options
        .iter()
        .map(|option| SelectOption {
            id: option.id.to_owned(),
            label: option.label.to_owned(),
            trigger_label: option.trigger_label.map(str::to_owned),
            ..SelectOption::default()
        })
        .collect();
    let value = Signal::derive(move || {
        let active = sort.active.get();
        let chosen = options.iter().find(|option| Some(option.sort) == active);
        chosen.map_or("", |option| option.id).to_owned()
    });
    let choose = move |id: String| {
        if let Some(option) = options.iter().find(|option| option.id == id) {
            sort.choose(option.sort);
        }
    };
    view! {
        <div role="columnheader" aria-label=header class="flex min-w-0 items-center">
            <Select
                value=value
                aria_label=label
                class=SORT_SELECT_CLASS
                options=listed
                on_change=choose
            />
        </div>
    }
}

fn column_header<R: Send + Sync + 'static>(
    sort: TableSort<R>,
    column: DataTableColumn<R>,
) -> impl IntoView {
    let DataTableColumn {
        id,
        header,
        hide_header,
        align,
        sort_value,
        ..
    } = column;
    let direction = Memo::new(move |_| {
        let active = sort.active.get();
        active
            .filter(|sort| sort.column_id == id)
            .map(|sort| sort.direction)
    });
    let aligned = |base| cn!(base, (align == Align::Right).then_some(RIGHT_ALIGNED_CLASS));
    let label = if sort_value.is_some() {
        let arrow = move || {
            direction.get().map(|direction| {
                let icon = match direction {
                    SortDirection::Asc => &icons::ARROW_UP,
                    SortDirection::Desc => &icons::ARROW_DOWN,
                };
                view! { <Icon icon=icon size=SORT_ICON_SIZE /> }
            })
        };
        view! {
            <button type="button" on:click=move |_| sort.toggle(id) class=aligned(SORT_BUTTON_CLASS)>
                {header}
                {arrow}
            </button>
        }
        .into_any()
    } else {
        let text = if hide_header {
            view! { <span class="sr-only">{header}</span> }.into_any()
        } else {
            header.into_any()
        };
        view! { <span class=aligned(PLAIN_HEADER_CLASS)>{text}</span> }.into_any()
    };
    let aria_sort = move || match direction.get() {
        Some(SortDirection::Asc) => "ascending",
        Some(SortDirection::Desc) => "descending",
        None => "none",
    };
    view! {
        <div role="columnheader" aria-sort=aria_sort class="flex min-w-0">
            {label}
        </div>
    }
}
