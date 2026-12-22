use super::config::{
    CURRENT_CLASS, GROUP_CLASS, MOVE_KEYS, OPTION_ACTIVE_CLASS, OPTION_CLASS, ROOT_CLASS,
    TOOLTIP_CLASS,
};
use crate::dom::{aria, use_radio_group};
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use oi_core::cn;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RarityOption {
    pub id: &'static str,
    pub label: &'static str,
    /// In-game tier colour of the circle.
    pub color: &'static str,
}

/// A row of rarity-coloured circles acting as a radio group. The chosen rarity is also written out
/// next to the circles, so colour is never the only cue (and touch screens, with no hover, see it).
#[component]
pub fn RarityPicker(
    label: &'static str,
    options: Vec<RarityOption>,
    #[prop(into)] value: Signal<&'static str>,
    #[prop(into)] on_change: Callback<&'static str>,
) -> impl IntoView {
    let group = use_radio_group(
        options.iter().map(|option| option.id).collect(),
        value,
        on_change,
    );
    let selected = group.selected();
    let radio = move |(index, option): (usize, RarityOption)| {
        let active = Memo::new(move |_| selected.get() == index);
        let on_key_down = move |event: KeyboardEvent| {
            if MOVE_KEYS.contains(&event.key().as_str()) {
                group.on_key_down(&event, index);
            }
        };
        view! {
            <button
                node_ref=group.button(index)
                type="button"
                role="radio"
                aria-checked=move || aria(active.get())
                aria-label=option.label
                tabindex=move || group.tab_index(index)
                on:click=move |_| on_change.run(option.id)
                on:keydown=on_key_down
                style=format!("background-color: {0}; color: {0}", option.color)
                class=move || cn!(OPTION_CLASS, active.get().then_some(OPTION_ACTIVE_CLASS))
            >
                <span role="tooltip" class=TOOLTIP_CLASS>
                    {option.label}
                </span>
            </button>
        }
    };
    let radios = options
        .iter()
        .copied()
        .enumerate()
        .map(radio)
        .collect_view();
    let current = move || options.get(selected.get()).map(|option| option.label);
    view! {
        <div class=ROOT_CLASS>
            <span>{label}</span>
            <div role="radiogroup" aria-label=label class=GROUP_CLASS>
                {radios}
            </div>
            <span aria-hidden="true" class=CURRENT_CLASS>
                {current}
            </span>
        </div>
    }
}
