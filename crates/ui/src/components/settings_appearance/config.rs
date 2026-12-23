use super::scheme_preview::PreviewMode;
use gpui::{Pixels, px};
use oi_core::copy::settings::appearance::color_schemes;
use oi_core::theme::ColorScheme;

pub const GAP: Pixels = px(12.0);
/// In a page of these widths, the pickers have more columns.
const MEDIUM: Pixels = px(576.0);
const WIDE: Pixels = px(768.0);

pub fn scheme_columns(room: Pixels) -> u16 {
    if room >= MEDIUM { 3 } else { 1 }
}

pub fn theme_columns(room: Pixels) -> u16 {
    if room >= WIDE {
        5
    } else if room >= MEDIUM {
        3
    } else {
        2
    }
}

pub const fn scheme_label(scheme: ColorScheme) -> &'static str {
    match scheme {
        ColorScheme::System => color_schemes::SYSTEM,
        ColorScheme::Light => color_schemes::LIGHT,
        ColorScheme::Dark => color_schemes::DARK,
    }
}

pub const fn preview_of(scheme: ColorScheme) -> PreviewMode {
    match scheme {
        ColorScheme::System => PreviewMode::Split,
        ColorScheme::Light => PreviewMode::Light,
        ColorScheme::Dark => PreviewMode::Dark,
    }
}
