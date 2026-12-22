use leptos::prelude::*;
use oi_core::copy::common::LOADING;

/// Wraps a skeleton so assistive tech hears "Loading…" once instead of nothing.
#[component]
pub fn LoadingRegion(
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div role="status" aria-busy="true" class=move || class.get()>
            <span class="sr-only">{LOADING}</span>
            {children()}
        </div>
    }
}
