use super::config::NAME_CLASS;
use leptos::prelude::*;
use oi_core::cn;

/// An account's name, truncating when the spot is narrow.
#[component]
pub fn AccountName(
    #[prop(into)] name: Signal<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! { <span class=move || cn!(NAME_CLASS, class.get())>{name}</span> }
}
