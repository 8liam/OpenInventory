use super::config::STACK_CLASS;
use crate::components::color_scheme_picker::ColorSchemePicker;
use crate::components::settings_section::SettingsSection;
use crate::components::theme_picker::ThemePicker;
use crate::dom::use_media_query;
use crate::stores::{SETTINGS, update_settings};
use leptos::prelude::*;
use oi_core::copy::settings::appearance::{COLOR_SCHEME, PALETTE};
use oi_core::theme::{ColorScheme, DARK_MEDIA_QUERY, PaletteId, get_palette, resolve_color_scheme};

/// Settings > Appearance: colour scheme and theme palette.
#[component]
pub fn SettingsAppearance() -> impl IntoView {
    let color_scheme = Memo::new(|_| SETTINGS.with(|settings| settings.color_scheme));
    let palette = Memo::new(|_| SETTINGS.with(|settings| settings.palette));
    let system_prefers_dark = use_media_query(DARK_MEDIA_QUERY);
    let set_color_scheme =
        |scheme: ColorScheme| update_settings(|settings| settings.color_scheme = scheme);
    let set_palette = |palette: PaletteId| update_settings(|settings| settings.palette = palette);
    view! {
        <div class=STACK_CLASS>
            <SettingsSection title=COLOR_SCHEME plain=true>
                <ColorSchemePicker
                    value=color_scheme
                    aria_label=COLOR_SCHEME
                    palette=Signal::derive(move || get_palette(palette.get()))
                    on_change=set_color_scheme
                />
            </SettingsSection>
            <SettingsSection title=PALETTE plain=true>
                <ThemePicker
                    value=palette
                    aria_label=PALETTE
                    scheme=Signal::derive(move || {
                        resolve_color_scheme(color_scheme.get(), system_prefers_dark.get())
                    })
                    on_change=set_palette
                />
            </SettingsSection>
        </div>
    }
}
