use super::config::{ACTIVE_CLASS, BASE_CLASS, CHECK_CLASS, CHECK_SIZE, CHECK_STROKE, IDLE_CLASS};
use crate::dom::aria;
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::cn;

/// A toggle chip: lime with a tick when active, an outline otherwise.
#[component]
pub fn Pill(
    #[prop(into)] active: Signal<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(into)] on_click: Callback<()>,
    children: Children,
) -> impl IntoView {
    let check = move || {
        active.get().then(|| {
            view! {
                <Icon icon=&icons::CHECK size=CHECK_SIZE stroke_width=CHECK_STROKE class=CHECK_CLASS />
            }
        })
    };
    view! {
        <button
            type="button"
            aria-pressed=move || aria(active.get())
            disabled=disabled
            class=move || cn!(BASE_CLASS, if active.get() { ACTIVE_CLASS } else { IDLE_CLASS })
            on:click=move |_| on_click.run(())
        >
            {check}
            {children()}
        </button>
    }
}
