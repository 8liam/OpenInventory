use crate::components::scheme_preview::PreviewMode;
use oi_core::copy::settings::appearance::color_schemes;
use oi_core::theme::ColorScheme;

/// How each choice is previewed.
pub const fn preview_mode(scheme: ColorScheme) -> PreviewMode {
    match scheme {
        ColorScheme::System => PreviewMode::Split,
        ColorScheme::Light => PreviewMode::Light,
        ColorScheme::Dark => PreviewMode::Dark,
    }
}

pub const fn label(scheme: ColorScheme) -> &'static str {
    match scheme {
        ColorScheme::System => color_schemes::SYSTEM,
        ColorScheme::Light => color_schemes::LIGHT,
        ColorScheme::Dark => color_schemes::DARK,
    }
}

pub const GROUP_CLASS: &str = "grid grid-cols-1 gap-3 @xl:grid-cols-3";
pub const CARD_CLASS: &str = "flex flex-col gap-2 rounded-lg border bg-card p-2.5 text-center text-muted-foreground transition-colors hover:bg-muted";
/// Selected: ink border plus a semibold label, so it reads without colour.
pub const SELECTED_CLASS: &str =
    "border-accent-ink font-semibold text-foreground outline outline-1 outline-accent-ink";
pub const LABEL_CLASS: &str = "pb-0.5 text-[13px]";
