use super::accounts::Accounts;
use super::filters::Filters;
use crate::components::button::Button;
use crate::components::select::{MIN_LIST_WIDTH, Select};
use crate::components::tiers_help::TiersHelp;
use crate::components::view_toggle::ViewToggle;
use crate::dom::{aria, controlled_input};
use crate::icons::{self, Icon};
use crate::stores::VIEW_MODE;
use leptos::prelude::*;
use oi_core::copy::{common, item_columns, items as copy};
use oi_core::items::items_page_config::{
    ACCOUNT_SELECT_CLASS, HIGHLIGHTS_TOGGLE_CLASS, ICON_SIZE, LOCATION_LIST_MIN_WIDTH,
    SEARCH_CLASS, SELECT_CLASS, TOGGLES_CLASS,
};

const ICON_ON_CLASS: &str = "text-accent-strong";
const ICON_OFF_CLASS: &str = "text-muted-foreground";

/// The search field, the pickers and the toggles.
#[component]
pub fn FilterControls(filters: Filters, accounts: Accounts) -> impl IntoView {
    let Filters {
        query,
        highlights_only,
        ..
    } = filters;
    let account_picker = move || {
        accounts.all.get().then(|| {
            view! {
                <Select
                    value=filters.account
                    aria_label=copy::ACCOUNT_FILTER_LABEL
                    class=ACCOUNT_SELECT_CLASS
                    options=accounts.options
                    on_change=move |id| filters.pick_account(id)
                />
            }
        })
    };
    let location_picker = move || {
        let list_min_width = if accounts.all.get() {
            LOCATION_LIST_MIN_WIDTH.into()
        } else {
            MIN_LIST_WIDTH
        };
        view! {
            <Select
                value=filters.location
                aria_label=item_columns::LOCATION
                class=SELECT_CLASS
                list_min_width=list_min_width
                options=filters.location_options
                on_change=move |id| filters.pick_location(id)
            />
        }
    };
    let gem_class = move || {
        if highlights_only.get() {
            ICON_ON_CLASS
        } else {
            ICON_OFF_CLASS
        }
    };
    view! {
        <input
            value=query.get_untracked()
            prop:value=query
            on:input=controlled_input(query.into(), Callback::new(move |text| query.set(text)))
            placeholder=common::SEARCH_PLACEHOLDER
            aria-label=common::SEARCH_PLACEHOLDER
            class=SEARCH_CLASS
        />
        {account_picker}
        {location_picker}
        <Select
            value=filters.kind
            aria_label=item_columns::TYPE
            class=SELECT_CLASS
            options=filters.type_options
            on_change=move |id| filters.pick_type(id)
        />
        <div class=TOGGLES_CLASS>
            <Button
                attr:aria-pressed=move || aria(highlights_only.get())
                on:click=move |_| highlights_only.update(|on| *on = !*on)
                class=HIGHLIGHTS_TOGGLE_CLASS
            >
                <Icon icon=&icons::GEM size=ICON_SIZE class=gem_class />
                {copy::HIGHLIGHTS_ONLY}
            </Button>
            <TiersHelp />
            <ViewToggle
                value=Signal::derive(|| VIEW_MODE.get())
                on_change=|mode| VIEW_MODE.set(mode)
            />
        </div>
    }
}
