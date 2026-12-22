use super::config::{LAYER_CLASS, ROOT_CLASS, SPLIT_CLIP};
use super::mini_ui::MiniUi;
use leptos::prelude::*;
use oi_core::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewMode {
    Light,
    Dark,
    /// The light variant on the left and the dark on the right.
    Split,
}

/// The mini UI in a light, dark or half-and-half (system) frame.
#[component]
pub fn SchemePreview(
    /// Previewed in this palette's colours.
    #[prop(into)]
    palette: Signal<&'static Palette>,
    mode: PreviewMode,
) -> impl IntoView {
    let light = Signal::derive(move || &palette.get().light);
    let dark = Signal::derive(move || &palette.get().dark);
    let base = if mode == PreviewMode::Dark {
        dark
    } else {
        light
    };
    let half = (mode == PreviewMode::Split).then(|| {
        view! {
            <div class=LAYER_CLASS style:clip-path=SPLIT_CLIP>
                <MiniUi variant=dark />
            </div>
        }
    });
    view! {
        <div class=ROOT_CLASS aria-hidden="true">
            <div class=LAYER_CLASS>
                <MiniUi variant=base />
            </div>
            {half}
        </div>
    }
}
