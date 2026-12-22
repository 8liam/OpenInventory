use super::config::{
    BACKDROP_CLASS, FALLBACK_CLASS, FALLBACK_ICON_SIZE, IMAGE_CLASS, PLACEHOLDER_CLASS,
    RARITY_CLASS, ROOT_CLASS,
};
use crate::icons::{self, Icon};
use crate::loaded_images::{is_image_loaded, mark_image_loaded};
use crate::view::shown;
use leptos::prelude::*;
use oi_core::cn;

/// Shared one-layer mask. Only the paint colour changes between items.
#[component]
pub fn ItemThumbBackdrop(#[prop(optional, into)] rarity_color: MaybeProp<String>) -> impl IntoView {
    let style = move || rarity_color.get().map(|color| format!("color: {color}"));
    view! { <span aria-hidden="true" class=BACKDROP_CLASS style=style></span> }
}

/// Where an image is on its way to the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Picture {
    Missing,
    Loading,
    Loaded,
    Failed,
}

#[component]
pub fn ItemThumb(
    #[prop(optional, into)] image_url: MaybeProp<String>,
    #[prop(optional, into)] rarity_color: MaybeProp<String>,
    /// Off when the surrounding card already shows a rarity key.
    #[prop(default = true)]
    show_rarity_bar: bool,
    /// Square side in px; leave out to size it from `class` (e.g. a card thumbnail).
    #[prop(optional)]
    size: Option<u32>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let url = Memo::new(move |_| shown(image_url));
    let loaded_url = RwSignal::new(None::<String>);
    let failed_url = RwSignal::new(None::<String>);
    let picture = Memo::new(move |_| {
        let url = url.read();
        let Some(address) = url.as_deref() else {
            return Picture::Missing;
        };
        if failed_url.read().as_deref() == Some(address) {
            Picture::Failed
        } else if loaded_url.read().as_deref() == Some(address) || is_image_loaded(address) {
            // An address decoded earlier (or preloaded) shows at once instead of fading in again.
            Picture::Loaded
        } else {
            Picture::Loading
        }
    });
    let has_image = Memo::new(move |_| url.read().is_some());
    let on_load = move |_| {
        if let Some(url) = url.get_untracked() {
            mark_image_loaded(url.clone());
            loaded_url.set(Some(url));
        }
    };
    // Rarity is item data: a 2px key along the bottom edge, never a wash.
    let rarity = move || {
        shown(rarity_color)
            .filter(|_| show_rarity_bar)
            .map(|color| {
                let style = format!("background: {color}");
                view! { <span aria-hidden="true" class=RARITY_CLASS style=style></span> }
            })
    };
    let placeholder = move || {
        (picture.get() == Picture::Loading)
            .then(|| view! { <span aria-hidden="true" class=PLACEHOLDER_CLASS></span> })
    };
    let opacity = move || match picture.get() {
        Picture::Loaded => "opacity-100",
        _ => "opacity-0",
    };
    let image = move || {
        has_image.get().then(|| {
            view! {
                <img
                    alt=""
                    loading="lazy"
                    decoding="async"
                    width=size
                    height=size
                    hidden=move || picture.get() == Picture::Failed
                    class=move || cn!(IMAGE_CLASS, opacity())
                    src=move || url.get()
                    on:load=on_load
                    on:error=move |_| failed_url.set(url.get_untracked())
                />
            }
        })
    };
    let fallback = move || {
        (picture.get() == Picture::Failed).then(|| {
            view! {
                <Icon icon=&icons::IMAGE_OFF size=FALLBACK_ICON_SIZE class=FALLBACK_CLASS />
            }
        })
    };
    view! {
        <div
            class=move || cn!(ROOT_CLASS, class.get())
            style=size.map(|size| format!("width: {size}px; height: {size}px"))
        >
            <ItemThumbBackdrop rarity_color=rarity_color />
            {rarity}
            {placeholder}
            {image}
            {fallback}
        </div>
    }
}
