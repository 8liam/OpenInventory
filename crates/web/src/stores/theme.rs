use crate::dom::{Guard, Phase, listen};
use leptos::logging::error;
use leptos::prelude::{document, window};
use oi_core::theme::{
    ColorScheme, DARK_MEDIA_QUERY, PaletteId, resolve_color_scheme, theme_properties,
};
use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlElement, MediaQueryList};

/// The resolved scheme, `light` or `dark`: Tailwind's `dark:` variant keys off it.
const SCHEME_ATTRIBUTE: &str = "data-theme";
const PALETTE_ATTRIBUTE: &str = "data-palette";

fn dark_query() -> Option<MediaQueryList> {
    window().match_media(DARK_MEDIA_QUERY).ok().flatten()
}

/// Writes the palette's tokens to the root element.
pub fn apply_theme(color_scheme: ColorScheme, palette: PaletteId) {
    let root = document().document_element();
    let Some(root) = root.and_then(|root| root.dyn_into::<HtmlElement>().ok()) else {
        return;
    };
    let system_prefers_dark = dark_query().is_some_and(|query| query.matches());
    let scheme = resolve_color_scheme(color_scheme, system_prefers_dark);
    match theme_properties(palette, scheme) {
        Ok(properties) => {
            let style = root.style();
            for property in properties {
                // Writes fail only for a read-only style, which an element's own never is.
                let _ = match &property.value {
                    Some(value) => style.set_property(&property.name, value),
                    None => style.remove_property(&property.name).map(|_| ()),
                };
            }
        }
        // Every palette is covered by a test in oi-core, so this is a bug there.
        Err(cause) => error!(
            "The {} palette has an invalid colour: {cause}",
            palette.as_str()
        ),
    }
    let _ = root.set_attribute(SCHEME_ATTRIBUTE, scheme.as_str());
    let _ = root.set_attribute(PALETTE_ATTRIBUTE, palette.as_str());
}

/// Runs `on_change` whenever the OS flips between light and dark, for as long as the page lives.
pub fn on_system_scheme_change(on_change: impl Fn() + 'static) {
    if let Some(query) = dark_query() {
        listen(&query, "change", Phase::Bubble, move |_: Event| on_change()).forever();
    }
}
