use super::IconRef;
use leptos::prelude::*;

const DEFAULT_STROKE_WIDTH: f64 = 2.0;

/// A decorative icon, hidden from assistive tech as lucide-react's are.
#[component]
pub fn Icon(
    #[prop(into)] icon: Signal<IconRef>,
    /// Side of the square in px.
    size: u32,
    #[prop(default = DEFAULT_STROKE_WIDTH)] stroke_width: f64,
    #[prop(optional, into)] class: Signal<String>,
) -> impl IntoView {
    let classes = move || {
        let class = class.get();
        let base = icon.get().class;
        if class.is_empty() {
            base.to_owned()
        } else {
            format!("{base} {class}")
        }
    };
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width=size
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width=stroke_width
            stroke-linecap="round"
            stroke-linejoin="round"
            class=classes
            aria-hidden="true"
            inner_html=move || icon.get().children
        ></svg>
    }
}
