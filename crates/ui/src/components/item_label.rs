use super::item_thumb::{ItemThumb, ThumbSize};
use super::spaced_text::spaced_truncated;
use super::text::{named, text};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Div, FontWeight, HighlightStyle, Hsla, Pixels, SharedString, StyledText,
    Window, div, prelude::*, px,
};
use oi_core::watchlist::types::WatchlistCatalogItem;

const NAME_SEPARATOR: &str = " | ";
const WEAPON_SIZE: Pixels = px(11.0);
/// `tracking-wide`.
const WEAPON_TRACKING: f32 = 0.025;
const NAME_LINE: Pixels = px(16.0);
const CLAMPED_LINES: usize = 2;
/// In a compact table on a narrow window.
const NARROW_SIDE: f32 = 32.0;
const NARROW_GAP: f32 = 8.0;

/// How the skin's name fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameFit {
    /// One line that ends in an ellipsis.
    Single,
    /// At most two lines.
    Double,
    /// As many lines as it takes.
    Wrap,
}

impl NameFit {
    /// One line, or two on a phone.
    pub fn responsive(window: &Window) -> Self {
        if Viewport::of(window).is_medium_up() {
            Self::Single
        } else {
            Self::Double
        }
    }
}

/// What a label shows of an item.
#[derive(Clone)]
pub struct Item {
    pub name: SharedString,
    pub image_url: Option<SharedString>,
    pub rarity: Option<SharedString>,
}

impl From<&WatchlistCatalogItem> for Item {
    fn from(item: &WatchlistCatalogItem) -> Self {
        Self {
            name: item.market_hash_name.clone().into(),
            image_url: item.image_url.clone().map(Into::into),
            rarity: item.rarity_color.clone().map(Into::into),
        }
    }
}

/// "AK-47 | Redline" becomes "AK-47" and "Redline"; a name without a skin has no weapon.
pub fn split_item_name(name: &str) -> (Option<&str>, &str) {
    match name.split_once(NAME_SEPARATOR) {
        Some((weapon, skin)) => (Some(weapon), skin),
        None => (None, name),
    }
}

/// Thumbnail plus weapon and skin name: the one way items are identified across the app.
pub fn item_label(item: Item, side: f32, fit: NameFit, cx: &App) -> Div {
    ItemLabel::new(item, side, fit).element(cx)
}

/// A label with more in it than the item's name.
pub struct ItemLabel {
    pub item: Item,
    pub side: f32,
    pub fit: NameFit,
    /// Between the picture and the name.
    pub gap: f32,
    /// What the player called the item.
    pub custom_name: Option<SharedString>,
    /// Lines below the name.
    pub below: Vec<AnyElement>,
}

impl ItemLabel {
    pub const GAP: f32 = 12.0;

    pub fn new(item: Item, side: f32, fit: NameFit) -> Self {
        Self {
            item,
            side,
            fit,
            gap: Self::GAP,
            custom_name: None,
            below: Vec::new(),
        }
    }

    /// A smaller picture where the window is narrow.
    pub fn compact_on_narrow(self, window: &Window) -> Self {
        if Viewport::of(window).is_small_up() {
            return self;
        }
        Self {
            side: NARROW_SIDE,
            gap: NARROW_GAP,
            ..self
        }
    }

    pub fn element(self, cx: &App) -> Div {
        let muted = colors(cx).muted_foreground;
        let (weapon, skin) = split_item_name(&self.item.name);
        let weapon = weapon.filter(|weapon| !weapon.is_empty()).map(|weapon| {
            spaced_truncated(weapon.to_uppercase(), WEAPON_TRACKING)
                .mb(px(2.0))
                .text_size(WEAPON_SIZE)
                .line_height(WEAPON_SIZE)
                .text_color(muted)
        });
        let skin = skin_name(skin, self.custom_name.as_ref(), muted);
        let skin = match self.fit {
            NameFit::Single => skin.min_w(px(0.0)).truncate(),
            NameFit::Double => skin
                .whitespace_normal()
                .text_ellipsis()
                .line_clamp(CLAMPED_LINES),
            NameFit::Wrap => skin.whitespace_normal(),
        };
        div()
            .flex()
            .min_w(px(0.0))
            .items_center()
            .gap(px(self.gap))
            .child(ItemThumb {
                url: self.item.image_url,
                rarity: self.item.rarity,
                size: ThumbSize::Square(self.side),
            })
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .children(weapon)
                    .child(skin.line_height(NAME_LINE))
                    .children(self.below),
            )
    }
}

/// The skin's name, and after it the player's own in a quieter colour.
pub fn skin_name(skin: &str, custom_name: Option<&SharedString>, muted: Hsla) -> Div {
    let Some(custom_name) = custom_name.filter(|name| !name.is_empty()) else {
        return text(skin.to_owned());
    };
    let name = SharedString::from(format!("{skin} \u{201c}{custom_name}\u{201d}"));
    let quiet = HighlightStyle {
        color: Some(muted),
        font_weight: Some(FontWeight::NORMAL),
        ..HighlightStyle::default()
    };
    let styled = StyledText::new(name.clone()).with_highlights([(skin.len()..name.len(), quiet)]);
    named(&name).child(styled)
}

#[cfg(test)]
mod tests {
    use super::split_item_name;

    #[test]
    fn splits_weapon_and_skin_at_the_first_separator() {
        assert_eq!(
            split_item_name("AK-47 | Redline"),
            (Some("AK-47"), "Redline")
        );
        assert_eq!(split_item_name("A | B | C"), (Some("A"), "B | C"));
        assert_eq!(
            split_item_name("Dreams & Nightmares Case"),
            (None, "Dreams & Nightmares Case")
        );
    }
}
