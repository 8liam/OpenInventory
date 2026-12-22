//! Published colours of each scheme mapped onto the tokens. Where a published colour missed the
//! readability floors in `theme/tests` (Tokyo Night Day, Nord light, Rosé Pine Dawn, Solarized,
//! One Light and the dark Solarized/Dracula muted text) it was shifted slightly darker or lighter.
//! Light accents and statuses are likewise deepened where the pastel original is unreadable as text
//! on its background. Status, accent and card text pairs are held to the same floors, which moves
//! lightness only; Solarized and One light accents carry a dark foreground so the accent itself
//! keeps its yellow.

mod catppuccin;
mod default_palette;
mod dracula;
mod github;
mod gruvbox;
mod nord;
mod one;
mod rose_pine;
mod solarized;
mod tokyo_night;

use super::types::{Palette, PaletteId};

pub fn get_palette(id: PaletteId) -> &'static Palette {
    match id {
        PaletteId::Default => &default_palette::PALETTE,
        PaletteId::Catppuccin => &catppuccin::PALETTE,
        PaletteId::TokyoNight => &tokyo_night::PALETTE,
        PaletteId::Nord => &nord::PALETTE,
        PaletteId::Dracula => &dracula::PALETTE,
        PaletteId::Gruvbox => &gruvbox::PALETTE,
        PaletteId::RosePine => &rose_pine::PALETTE,
        PaletteId::Solarized => &solarized::PALETTE,
        PaletteId::Github => &github::PALETTE,
        PaletteId::One => &one::PALETTE,
    }
}

/// Every palette, in the order the picker shows them.
pub fn palettes() -> impl Iterator<Item = &'static Palette> {
    PaletteId::ALL.into_iter().map(get_palette)
}
