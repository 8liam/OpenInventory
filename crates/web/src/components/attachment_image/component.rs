use super::config::{FALLBACK_CLASS, ICON_RATIO};
use crate::icons::{self, Icon};
use crate::view::shown;
use leptos::prelude::*;
use oi_core::cn;

/// A sticker, charm or item picture. A failed load keeps the same box and name instead of the
/// browser's broken glyph. An empty name marks it as decorative.
#[component]
pub fn AttachmentImage(
    #[prop(into)] src: Signal<String>,
    /// Names the image, and its placeholder if it fails to load.
    #[prop(into)]
    name: Signal<String>,
    /// Square side in px.
    size: u32,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let failed_src = RwSignal::new(None::<String>);
    let failed = Memo::new(move |_| failed_src.read().as_ref() == Some(&*src.read()));
    let label = move || shown(name.into());
    let picture = move || {
        view! {
            <img
                loading="lazy"
                decoding="async"
                width=size
                height=size
                class=move || class.get()
                alt=move || name.get()
                src=move || src.get()
                on:error=move |_| failed_src.set(Some(src.get_untracked()))
            />
        }
    };
    let placeholder = move || {
        view! {
            <span
                role=move || label().map(|_| "img")
                aria-label=label
                aria-hidden=move || label().is_none().then_some("true")
                class=move || cn!(FALLBACK_CLASS, class.get())
                style=format!("width: {size}px; height: {size}px")
            >
                <Icon icon=&icons::IMAGE_OFF size=(f64::from(size) * ICON_RATIO).round() as u32 />
            </span>
        }
    };
    move || {
        if failed.get() {
            placeholder().into_any()
        } else {
            picture().into_any()
        }
    }
}
