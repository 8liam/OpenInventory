use super::config::{CARD_CLASS, GROUP_CLASS, LABEL_CLASS, SELECTED_CLASS, label, preview_mode};
use crate::components::scheme_preview::SchemePreview;
use crate::dom::{aria, use_radio_group};
use leptos::prelude::*;
use oi_core::cn;
use oi_core::theme::{ColorScheme, Palette};

/// System, light and dark as preview cards, painted in the chosen palette.
#[component]
pub fn ColorSchemePicker(
    #[prop(into)] value: Signal<ColorScheme>,
    #[prop(into)] on_change: Callback<ColorScheme>,
    /// Previews are painted in this palette.
    #[prop(into)]
    palette: Signal<&'static Palette>,
    #[prop(into)] aria_label: Signal<String>,
) -> impl IntoView {
    let group = use_radio_group(ColorScheme::ALL.to_vec(), value, on_change);
    let card = move |(index, scheme): (usize, ColorScheme)| {
        let selected = Memo::new(move |_| value.get() == scheme);
        view! {
            <button
                node_ref=group.button(index)
                type="button"
                role="radio"
                aria-checked=move || aria(selected.get())
                tabindex=move || group.tab_index(index)
                on:click=move |_| on_change.run(scheme)
                on:keydown=move |event| group.on_key_down(&event, index)
                class=move || cn!(CARD_CLASS, selected.get().then_some(SELECTED_CLASS))
            >
                <SchemePreview palette=palette mode=preview_mode(scheme) />
                <span class=LABEL_CLASS>{label(scheme)}</span>
            </button>
        }
    };
    view! {
        <div role="radiogroup" aria-label=move || aria_label.get() class=GROUP_CLASS>
            {ColorScheme::ALL.into_iter().enumerate().map(card).collect_view()}
        </div>
    }
}
