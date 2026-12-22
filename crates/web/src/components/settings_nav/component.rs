use super::config::{ACTIVE_CLASS, ICON_SIZE, ITEM_CLASS, NAV_CLASS};
use crate::icons::{Icon, IconRef};
use leptos::prelude::*;
use oi_core::cn;

#[derive(Clone, Copy, Debug)]
pub struct SettingsNavItem<T> {
    pub id: T,
    pub label: &'static str,
    pub icon: IconRef,
}

/// The settings category rail; a horizontally scrollable tab row when the page is narrow.
#[component]
pub fn SettingsNav<T>(
    items: Vec<SettingsNavItem<T>>,
    #[prop(into)] value: Signal<T>,
    #[prop(into)] on_change: Callback<T>,
    #[prop(into)] aria_label: String,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let button = move |SettingsNavItem { id, label, icon }| {
        let active = Memo::new(move |_| value.get() == id);
        view! {
            <button
                type="button"
                aria-current=move || active.get().then_some("page")
                on:click=move |_| on_change.run(id)
                class=move || cn!(ITEM_CLASS, active.get().then_some(ACTIVE_CLASS))
            >
                <Icon icon=icon size=ICON_SIZE />
                {label}
            </button>
        }
    };
    view! {
        <nav aria-label=aria_label class=NAV_CLASS>
            {items.into_iter().map(button).collect_view()}
        </nav>
    }
}
