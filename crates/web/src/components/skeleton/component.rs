use leptos::prelude::*;
use oi_core::cn;

/// One shimmering placeholder block; size it to match the content it stands in for.
#[component]
pub fn Skeleton(
    /// Size, radius and margins; the shimmer itself is applied for you.
    #[prop(optional, into)]
    class: Signal<String>,
    /// For sizes that come from config constants rather than Tailwind classes, as CSS text.
    #[prop(optional, into)]
    style: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span
            class=move || cn!("skeleton block rounded", class.get())
            style=move || style.get()
            aria-hidden="true"
        ></span>
    }
}
