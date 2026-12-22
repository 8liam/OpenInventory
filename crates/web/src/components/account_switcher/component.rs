use super::config::{
    ADD_BUTTON_CLASS, ADD_ICON_SIZE, ADD_OPTION_ID, HINT_CLASS, LIST_MIN_WIDTH, NAME_CLASS,
    ROOT_CLASS, ROW_CLASS,
};
use super::options::{Entry, options};
use crate::client::{Scope, use_account_scope, use_app_snapshot};
use crate::components::select::Select;
use crate::dom::use_id;
use crate::icons::{self, Icon};
use crate::stores::{open_add_account, select_account};
use crate::view::Slot;
use leptos::prelude::*;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::cn;
use oi_core::copy::accounts::{ADD, SWITCHER_LABEL};

/// Picks which account (or all of them) the app shows, and starts adding another.
#[component]
pub fn AccountSwitcher(#[prop(optional, into)] class: Signal<String>) -> impl IntoView {
    let snapshot = use_app_snapshot();
    let scope = use_account_scope();
    let status_id = use_id();
    let entries = Memo::new(move |_| {
        let snapshot = snapshot.read();
        snapshot.accounts.iter().map(Entry::of).collect::<Vec<_>>()
    });
    let several = Memo::new(move |_| entries.read().len() > 1);
    let options = Memo::new(move |_| options(&entries.read()));
    let value = Memo::new(move |_| match scope.get() {
        Some(Scope::One(id)) => id,
        Some(Scope::All) => ALL_ACCOUNTS.to_owned(),
        None => String::new(),
    });
    // The trigger's dot is colour only; its option's name and status line are read instead.
    let current = Memo::new(move |_| {
        let value = value.read();
        let options = options.read();
        options.iter().find(|option| option.id == *value).cloned()
    });
    let leading = move || {
        let current = current.read();
        current.as_ref()?.leading.as_ref().map(Slot::render)
    };
    let label = move || current.read().as_ref().map(|option| option.label.clone());
    let hint = move || {
        let hint = current.read().as_ref()?.hint.clone();
        hint.filter(|hint| !hint.is_empty())
    };
    let description = move || {
        let parts = [label(), hint()].into_iter().flatten();
        parts.collect::<Vec<_>>().join(", ")
    };
    let pick = move |id: String| {
        if id == ADD_OPTION_ID {
            open_add_account();
        } else {
            select_account(&id);
        }
    };
    let switch = move || {
        if several.get() {
            view! {
                <Select
                    value=value
                    aria_label=SWITCHER_LABEL
                    icon_trigger=&icons::ARROW_LEFT_RIGHT
                    list_min_width=LIST_MIN_WIDTH
                    described_by=status_id.to_string()
                    options=options
                    on_change=pick
                />
            }
            .into_any()
        } else {
            view! {
                <button
                    type="button"
                    title=ADD
                    aria-label=ADD
                    on:click=|_| open_add_account()
                    class=ADD_BUTTON_CLASS
                >
                    <Icon icon=&icons::PLUS size=ADD_ICON_SIZE />
                </button>
            }
            .into_any()
        }
    };
    let any = Memo::new(move |_| scope.read().is_some());
    move || {
        any.get().then(|| {
            view! {
                <div class=move || cn!(ROOT_CLASS, class.get())>
                    <div class=ROW_CLASS>
                        <div class=NAME_CLASS>
                            {leading} <span class="truncate">{label}</span>
                        </div>
                        {switch}
                    </div>
                    {move || hint().map(|hint| view! { <p class=HINT_CLASS>{hint}</p> })}
                    <span id=status_id class="sr-only">
                        {description}
                    </span>
                </div>
            }
        })
    }
}
