use super::burst::core;
use super::flashbang::{Pose, flashbang};
use crate::theme::{Colors, Theme};
use gpui::SharedString;
use oi_core::theme::{PaletteId, ResolvedScheme, palettes};

const IDLE: Pose = Pose {
    angle: 12.0,
    turn: 0.0,
};
const CHOSEN: Pose = Pose {
    angle: 8.0,
    turn: -3.0,
};

/// A theme as the picker shows it.
pub struct Swatch {
    pub palette: PaletteId,
    pub name: &'static str,
    pub colors: Colors,
    pub idle: SharedString,
    pub chosen: SharedString,
    /// The middle of its flash.
    pub core: SharedString,
}

/// Every theme in one scheme. Kept by the view, because painting them takes longer than a frame
/// should.
pub fn swatches(scheme: ResolvedScheme) -> Vec<Swatch> {
    let swatch = |palette: PaletteId, name| {
        let colors = Theme::new(palette, scheme).colors;
        Swatch {
            palette,
            name,
            colors,
            idle: flashbang(&colors, IDLE).into(),
            chosen: flashbang(&colors, CHOSEN).into(),
            core: core(&colors),
        }
    };
    palettes()
        .map(|palette| swatch(palette.id, palette.name))
        .collect()
}
