use super::config::{
    ANGLE_CHOSEN, ANGLE_IDLE, BURST_CLASS, BURST_ON_CLASS, CELL_CLASS, CELL_ON_CLASS, GRID_CLASS,
    NADE_CLASS, NADE_ON_CLASS, NAME_CLASS, NAME_ON_CLASS, STAGE_CLASS,
};
use crate::components::flash_burst::FlashBurst;
use crate::components::flashbang::Flashbang;
use crate::dom::{aria, use_radio_group};
use leptos::prelude::*;
use oi_core::cn;
use oi_core::theme::{Palette, PaletteId, ResolvedScheme, palettes};

/// The palettes as cards, each with a flashbang painted in its colours; the chosen one goes off.
#[component]
pub fn ThemePicker(
    #[prop(into)] value: Signal<PaletteId>,
    #[prop(into)] on_change: Callback<PaletteId>,
    /// Each grenade is painted in its theme as it looks in this scheme.
    #[prop(into)]
    scheme: Signal<ResolvedScheme>,
    #[prop(into)] aria_label: Signal<String>,
) -> impl IntoView {
    let ids = palettes().map(|palette| palette.id).collect();
    let group = use_radio_group(ids, value, on_change);
    let card = move |(index, palette): (usize, &'static Palette)| {
        let id = palette.id;
        let selected = Memo::new(move |_| value.get() == id);
        let variant = Signal::derive(move || palette.variant(scheme.get()));
        // The class, and what the chosen card adds to it.
        let lit = move |class: &'static str, on: &'static str| {
            move || cn!(class, selected.get().then_some(on))
        };
        let angle = move || {
            if selected.get() {
                ANGLE_CHOSEN
            } else {
                ANGLE_IDLE
            }
        };
        view! {
            <button
                node_ref=group.button(index)
                type="button"
                role="radio"
                aria-checked=move || aria(selected.get())
                tabindex=move || group.tab_index(index)
                on:click=move |_| on_change.run(id)
                on:keydown=move |event| group.on_key_down(&event, index)
                class=lit(CELL_CLASS, CELL_ON_CLASS)
            >
                <span class=STAGE_CLASS>
                    <FlashBurst
                        variant=variant
                        class=Signal::derive(lit(BURST_CLASS, BURST_ON_CLASS))
                    />
                    <Flashbang
                        variant=variant
                        angle=Signal::derive(angle)
                        class=Signal::derive(lit(NADE_CLASS, NADE_ON_CLASS))
                    />
                </span>
                <span class=lit(NAME_CLASS, NAME_ON_CLASS)>{palette.name}</span>
            </button>
        }
    };
    view! {
        <div role="radiogroup" aria-label=move || aria_label.get() class=GRID_CLASS>
            {palettes().enumerate().map(card).collect_view()}
        </div>
    }
}
