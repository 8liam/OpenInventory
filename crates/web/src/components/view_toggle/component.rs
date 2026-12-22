use super::config::{
    ACTIVE_CLASS, BUTTON_CLASS, GROUP_CLASS, GROUP_LABEL, ICON_SIZE, OPTIONS, ViewOption,
};
use crate::dom::aria;
use crate::icons::Icon;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::items::view_mode::ItemViewMode;

/// Same segmented control as the dashboard breakdown tabs, icon-only so it fits the page header.
#[component]
pub fn ViewToggle(
    #[prop(into)] value: Signal<ItemViewMode>,
    #[prop(into)] on_change: Callback<ItemViewMode>,
) -> impl IntoView {
    let buttons = OPTIONS.map(|ViewOption { id, label, icon }| {
        let active = move || value.get() == id;
        view! {
            <button
                type="button"
                aria-pressed=move || aria(active())
                aria-label=label
                title=label
                on:click=move |_| on_change.run(id)
                class=move || cn!(BUTTON_CLASS, active().then_some(ACTIVE_CLASS))
            >
                <Icon icon=icon size=ICON_SIZE />
            </button>
        }
    });
    view! {
        <div role="group" aria-label=GROUP_LABEL class=GROUP_CLASS>
            {buttons.collect_view()}
        </div>
    }
}
