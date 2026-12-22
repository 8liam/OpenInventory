use super::config::{ACTIVE_CLASS, BUTTON_CLASS, GROUP_CLASS};
use crate::dom::{aria, use_radio_group};
use leptos::prelude::*;
use oi_core::cn;

#[derive(Clone, Debug, PartialEq)]
pub struct SegmentedOption<T> {
    pub id: T,
    pub label: String,
}

/// A small set of mutually exclusive choices shown side by side; a radio group with arrow-key support.
#[component]
pub fn SegmentedControl<T>(
    #[prop(into)] value: Signal<T>,
    options: Vec<SegmentedOption<T>>,
    #[prop(into)] on_change: Callback<T>,
    #[prop(into)] aria_label: Signal<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let ids = options.iter().map(|option| option.id.clone()).collect();
    let group = use_radio_group(ids, value, on_change);
    let radio = move |(index, option): (usize, SegmentedOption<T>)| {
        let picked = option.id.clone();
        let active = Memo::new(move |_| *value.read() == option.id);
        view! {
            <button
                node_ref=group.button(index)
                type="button"
                role="radio"
                aria-checked=move || aria(active.get())
                tabindex=move || group.tab_index(index)
                class=move || cn!(BUTTON_CLASS, active.get().then_some(ACTIVE_CLASS))
                on:click=move |_| on_change.run(picked.clone())
                on:keydown=move |event| group.on_key_down(&event, index)
            >
                {option.label}
            </button>
        }
    };
    view! {
        <div role="radiogroup" aria-label=move || aria_label.get() class=GROUP_CLASS>
            {options.into_iter().enumerate().map(radio).collect_view()}
        </div>
    }
}
