use super::config::ROW_CLASS;
use leptos::prelude::*;
use oi_core::cn;

/// A wrapping line of chips with consistent spacing above and between them.
#[component]
pub fn ChipRow(#[prop(optional, into)] class: Signal<String>, children: Children) -> impl IntoView {
    view! { <div class=move || cn!(ROW_CLASS, class.get())>{children()}</div> }
}
