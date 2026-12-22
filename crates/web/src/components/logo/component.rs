use super::config::{FILL, NAME, PATH, VIEW_BOX};
use leptos::prelude::*;
use oi_core::cn;

#[component]
pub fn LogoMark(#[prop(optional, into)] class: Signal<String>) -> impl IntoView {
    view! {
        <svg viewBox=VIEW_BOX aria-hidden="true" class=move || cn!("size-6", class.get())>
            <path d=PATH fill=FILL></path>
        </svg>
    }
}

#[component]
pub fn Logo(
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional)] compact_below_360: bool,
) -> impl IntoView {
    view! {
        <span class=move || {
            cn!("flex items-center gap-2 text-[15px] font-semibold tracking-tight", class.get())
        }>
            <LogoMark />
            <span class=compact_below_360.then_some("max-[360px]:sr-only")>{NAME}</span>
        </span>
    }
}
