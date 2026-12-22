//! Every case of `tools/goldens/settings.cases.tsx`, drawn by the Rust components.

use crate::support::{Golden, mount};
use leptos::prelude::*;
use oi_core::theme::{ColorScheme, PaletteId, ResolvedScheme, get_palette};
use oi_web::components::color_scheme_picker::ColorSchemePicker;
use oi_web::components::scheme_preview::{PreviewMode, SchemePreview};
use oi_web::components::theme_picker::ThemePicker;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/settings.json");

#[wasm_bindgen_test]
async fn previews() {
    for (name, mode) in [
        ("preview light", PreviewMode::Light),
        ("preview dark", PreviewMode::Dark),
        ("preview split", PreviewMode::Split),
    ] {
        let palette = Signal::stored(get_palette(PaletteId::Default));
        let host = mount(move || view! { <SchemePreview palette=palette mode=mode /> }).await;
        Golden::new(GOLDEN).assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn pickers() {
    let golden = Golden::new(GOLDEN);
    let palette = Signal::stored(get_palette(PaletteId::Default));
    let host = mount(move || {
        view! {
            <ColorSchemePicker
                aria_label="Scheme"
                value=ColorScheme::Dark
                palette=palette
                on_change=|_| ()
            />
        }
    })
    .await;
    golden.assert("color scheme picker", &host);

    let host = mount(|| {
        view! {
            <ThemePicker
                aria_label="Theme"
                scheme=ResolvedScheme::Light
                value=PaletteId::Default
                on_change=|_| ()
            />
        }
    })
    .await;
    golden.assert("theme picker", &host);
}
