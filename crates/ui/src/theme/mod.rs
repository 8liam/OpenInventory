//! The palette in use, as GPUI colours, and the type scale.

mod color;
mod config;
mod type_scale;

pub use config::fonts;
pub use type_scale::{TypeScale, figure_features, tabular_features};

pub use color::mix;
use color::{ColorContext, parse_css_color};
use config::{
    BLACK, BORDER_STRONG_SHARE, BOX_BORDER, BOX_FILL, DISABLED_BOX_BORDER_SHARE, DISABLED_BOX_FILL,
    EMPTY_SLOT_SHARE, HOVER_SHARE, LIGHT_BORDER_STRONG, NEUTRAL_THUMB, SELECTION_SHARE,
    THUMB_BASE_SHARE, THUMB_LINE_SHARE, WEAR_FILL_SHARES,
};
use gpui::{App, Global, Hsla, Rgba, WindowAppearance};
use oi_core::settings::types::Settings;
use oi_core::theme::{
    PaletteId, ResolvedScheme, data_color, resolve_color_scheme, theme_properties,
};
use std::collections::HashMap;
use std::rc::Rc;

/// Every colour of the interface. Small enough to copy, so an element can hold on to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub border: Hsla,
    /// Frames: a step above the decorative hairline.
    pub border_strong: Hsla,
    pub control: Hsla,
    /// The frame of a text field.
    pub input: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub accent_edge: Hsla,
    /// The accent as a line or a letter.
    pub accent_ink: Hsla,
    pub primary: Hsla,
    pub primary_hover: Hsla,
    pub primary_foreground: Hsla,
    pub primary_edge: Hsla,
    pub success: Hsla,
    pub destructive: Hsla,
    /// The fill of a button that destroys something. Its words are white.
    pub destructive_solid: Hsla,
    pub destructive_solid_hover: Hsla,
    pub warning: Hsla,
    pub skeleton: Hsla,
}

/// What a thumbnail is painted with behind its picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThumbColors {
    pub base: Hsla,
    pub lines: Hsla,
    /// The 2px key along the bottom edge, for an item with a rarity.
    pub rarity: Option<Hsla>,
}

/// What an unticked box is painted with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxColors {
    pub fill: Hsla,
    pub border: Hsla,
}

pub struct Theme {
    pub scheme: ResolvedScheme,
    pub colors: Colors,
    variables: Rc<HashMap<String, String>>,
}

impl Global for Theme {}

impl Theme {
    pub fn new(palette: PaletteId, scheme: ResolvedScheme) -> Self {
        let properties = theme_properties(palette, scheme).unwrap_or_else(|error| {
            // Every palette is covered by a test in oi-core, so this is a bug there.
            tracing::error!(%error, "the {} palette has an invalid colour", palette.as_str());
            Vec::new()
        });
        let variables: HashMap<String, String> = properties
            .into_iter()
            .filter_map(|property| Some((property.name, property.value?)))
            .collect();
        let is_dark = scheme == ResolvedScheme::Dark;
        let context = ColorContext {
            variables: &variables,
            is_dark,
        };
        let token = |name: &str| parse_css_color(&format!("var({name})"), &context);
        let color = |name: &str| Hsla::from(token(name).unwrap_or(BLACK));
        let foreground = color("--foreground");
        let primary = token("--primary").unwrap_or(BLACK);
        let destructive_solid = token("--destructive-solid").unwrap_or(BLACK);
        let colors = Colors {
            background: color("--background"),
            foreground,
            card: color("--card"),
            muted: color("--muted"),
            muted_foreground: color("--muted-foreground"),
            border: color("--border"),
            border_strong: if is_dark {
                foreground.opacity(BORDER_STRONG_SHARE)
            } else {
                color(LIGHT_BORDER_STRONG)
            },
            control: color("--control-border"),
            input: color("--input"),
            accent: color("--accent"),
            accent_foreground: color("--accent-foreground"),
            accent_edge: color("--accent-edge"),
            accent_ink: color("--accent-strong"),
            primary: primary.into(),
            primary_hover: mix(primary, BLACK, HOVER_SHARE).into(),
            primary_foreground: color("--primary-foreground"),
            primary_edge: color("--primary-edge"),
            success: color("--success"),
            destructive: color("--destructive"),
            destructive_solid: destructive_solid.into(),
            destructive_solid_hover: mix(destructive_solid, BLACK, HOVER_SHARE).into(),
            warning: color("--warning"),
            skeleton: color("--skeleton"),
        };
        Self {
            scheme,
            colors,
            variables: Rc::new(variables),
        }
    }

    /// What somebody sees who has never changed the settings.
    pub fn of_the_system(cx: &App) -> Self {
        let settings = Settings::default();
        let prefers_dark = is_dark(cx.window_appearance());
        let scheme = resolve_color_scheme(settings.color_scheme, prefers_dark);
        Self::new(settings.palette, scheme)
    }

    /// Makes this the theme of every window, and of the editors in the text fields.
    pub fn apply(self, cx: &mut App) {
        let editors = &mut gpui_base::Theme::global_mut(cx).tokens.colors;
        editors.foreground = self.colors.foreground;
        editors.muted_foreground = self.colors.muted_foreground;
        editors.selection = self.colors.accent_ink.opacity(SELECTION_SHARE);
        cx.set_global(self);
        cx.refresh_windows();
    }

    pub fn is_dark(&self) -> bool {
        self.scheme == ResolvedScheme::Dark
    }

    fn parse(&self, css: &str) -> Option<Rgba> {
        let context = ColorContext {
            variables: &self.variables,
            is_dark: self.is_dark(),
        };
        parse_css_color(css, &context)
    }

    /// A chart's colour, written as CSS by oi-core.
    pub fn chart_color(&self, css: Option<&str>) -> Hsla {
        css.and_then(|css| self.parse(css))
            .map_or(self.colors.muted_foreground, Hsla::from)
    }

    /// Grey steps for the wear zones, the cleanest first.
    pub fn wear_fills(&self) -> [Hsla; WEAR_FILL_SHARES[0].len()] {
        let token = |name: &str| self.parse(name).unwrap_or(BLACK);
        let (ink, paper) = (token("var(--foreground)"), token("var(--background)"));
        WEAR_FILL_SHARES[usize::from(self.is_dark())].map(|share| mix(ink, paper, share).into())
    }

    /// A place in a storage unit that has nothing in it.
    pub fn slot_empty(&self) -> Hsla {
        if self.is_dark() {
            self.colors.foreground.opacity(EMPTY_SLOT_SHARE)
        } else {
            self.colors.border
        }
    }

    pub fn unticked_box(&self) -> BoxColors {
        let side = usize::from(self.is_dark());
        BoxColors {
            fill: BOX_FILL[side].into(),
            border: BOX_BORDER[side].into(),
        }
    }

    /// An unticked box that cannot be ticked.
    pub fn disabled_box(&self) -> BoxColors {
        let side = usize::from(self.is_dark());
        BoxColors {
            fill: DISABLED_BOX_FILL[side].into(),
            border: Hsla::from(BOX_BORDER[side]).opacity(DISABLED_BOX_BORDER_SHARE[side]),
        }
    }

    /// The colours behind an item's picture. `rarity` is the colour in the item's data.
    pub fn thumb_colors(&self, rarity: Option<&str>) -> ThumbColors {
        let side = usize::from(self.is_dark());
        let rarity = rarity.and_then(|color| self.parse(color));
        let tint = rarity.unwrap_or(NEUTRAL_THUMB[side]);
        let card = self.parse("var(--card)").unwrap_or(BLACK);
        ThumbColors {
            base: mix(tint, card, THUMB_BASE_SHARE[side]).into(),
            lines: mix(tint, BLACK, THUMB_LINE_SHARE[side]).into(),
            rarity: rarity.map(Hsla::from),
        }
    }
}

pub fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

pub fn colors(cx: &App) -> Colors {
    cx.global::<Theme>().colors
}

/// An item-data colour made safe on the card, as CSS for [`Theme::chart_color`].
pub fn safe_data_color(hex: &str) -> String {
    data_color(hex).unwrap_or_else(|_| hex.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As a screen shows it. GPUI's own conversion to a number rounds down instead.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "channels are 0 to 1"
    )]
    fn bytes(color: Hsla) -> [u8; 4] {
        let Rgba { r, g, b, a } = Rgba::from(color);
        [r, g, b, a].map(|channel| (channel * 255.0).round() as u8)
    }

    #[test]
    fn every_palette_gives_every_token_a_colour() {
        for palette in PaletteId::ALL {
            for scheme in ResolvedScheme::ALL {
                let theme = Theme::new(palette, scheme);
                let names = theme.variables.keys();
                let tokens: Vec<_> = names.filter(|name| name.starts_with("--")).collect();
                assert!(tokens.len() > 30, "{palette:?} {scheme:?} {tokens:?}");
                for name in tokens {
                    let css = format!("var({name})");
                    assert!(theme.parse(&css).is_some(), "{palette:?} {scheme:?} {name}");
                }
                assert_ne!(theme.colors.background, theme.colors.foreground);
            }
        }
    }

    /// Nord mixes its text colour with `transparent`.
    #[test]
    fn a_dark_palette_has_faint_lines_and_not_black_ones() {
        let nord = Theme::new(PaletteId::Nord, ResolvedScheme::Dark);
        assert_eq!(bytes(nord.colors.border), [0xec, 0xef, 0xf4, 0x14]);
        assert_eq!(bytes(nord.colors.muted), [0xec, 0xef, 0xf4, 0x0a]);
    }

    #[test]
    fn the_strong_border_follows_the_scheme() {
        let light = Theme::new(PaletteId::Default, ResolvedScheme::Light);
        let dark = Theme::new(PaletteId::Default, ResolvedScheme::Dark);
        assert_eq!(bytes(light.colors.border_strong), [0xd4, 0xd4, 0xd8, 0xff]);
        assert_eq!(bytes(dark.colors.border_strong), [0xf5, 0xf5, 0xf5, 0x1f]);
    }

    #[test]
    fn a_thumbnail_is_tinted_with_its_rarity_and_only_then_has_a_key() {
        let theme = Theme::new(PaletteId::Default, ResolvedScheme::Dark);
        let covert = theme.thumb_colors(Some("#eb4b4b"));
        // 18% of #eb4b4b over the #111111 card.
        assert_eq!(bytes(covert.base), [0x38, 0x1b, 0x1b, 0xff]);
        assert_eq!(covert.rarity.map(bytes), Some([0xeb, 0x4b, 0x4b, 0xff]));
        assert_eq!(theme.thumb_colors(None).rarity, None);
    }

    #[test]
    fn wear_zones_go_from_the_text_colour_towards_the_page() {
        let theme = Theme::new(PaletteId::Default, ResolvedScheme::Dark);
        let fills = theme.wear_fills();
        assert_eq!(bytes(fills[0]), bytes(theme.colors.foreground));
        // 35% of #f5f5f5 over #0a0a0a.
        assert_eq!(bytes(fills[2]), [0x5c, 0x5c, 0x5c, 0xff]);
    }

    #[test]
    fn an_unknown_chart_colour_is_the_muted_grey() {
        let theme = Theme::new(PaletteId::Default, ResolvedScheme::Light);
        assert_eq!(theme.chart_color(None), theme.colors.muted_foreground);
        assert_eq!(
            theme.chart_color(Some("nonsense")),
            theme.colors.muted_foreground
        );
        assert_eq!(
            bytes(theme.chart_color(Some("var(--chart-1)"))),
            [0x00, 0x51, 0xa0, 0xff]
        );
    }
}
