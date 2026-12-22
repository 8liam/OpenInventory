use super::item_thumb::{ItemThumb, ThumbSize};
use super::spaced_text::spaced_truncated;
use super::text::{named, text};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Div, FontWeight, HighlightStyle, Hsla, Pixels, SharedString, StyledText,
    Window, div, prelude::*, px, relative,
};
use oi_core::watchlist::types::WatchlistCatalogItem;

const NAME_SEPARATOR: &str = " | ";
const WEAPON_SIZE: Pixels = px(11.0);
/// `tracking-wide`.
const WEAPON_TRACKING: f32 = 0.025;
/// Between two words of a weapon's name that may wrap.
const WEAPON_SPACE: Pixels = px(3.5);
const NAME_LINE: Pixels = px(16.0);
/// A name that wraps is in the text of what it stands in, small or not.
const WRAPPED_NAME_LINE: f32 = 1.25;
/// After the last word of a line of a wrapped name, where a browser lets the space hang over the
/// edge and GPUI starts another line with it.
const NAME_SPACE: Pixels = px(4.5);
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
            weapon_name(weapon.to_uppercase(), self.fit)
                .mb(px(2.0))
                .text_size(WEAPON_SIZE)
                .line_height(WEAPON_SIZE)
                .text_color(muted)
        });
        let custom_name = self.custom_name.as_ref();
        let name = skin_name(skin, custom_name, muted);
        let skin = match self.fit {
            NameFit::Single => name.min_w(px(0.0)).truncate(),
            NameFit::Double => name
                .whitespace_normal()
                .text_ellipsis()
                .line_clamp(CLAMPED_LINES),
            NameFit::Wrap if custom_name.is_none() => wrapped_name(skin),
            NameFit::Wrap => name.whitespace_normal(),
        };
        let name_line = match self.fit {
            NameFit::Single | NameFit::Double => NAME_LINE.into(),
            NameFit::Wrap => relative(WRAPPED_NAME_LINE),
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
                    .child(skin.line_height(name_line))
                    .children(self.below),
            )
    }
}

/// The parts of a name between which a line may break, and whether a space follows: after a space,
/// and after a hyphen unless a number comes next, so "UMP-45" stays whole.
pub fn unbroken_parts(name: &str) -> Vec<(&str, bool)> {
    let mut parts = Vec::new();
    for word in name.split_inclusive(' ') {
        let is_spaced = word.ends_with(' ');
        let mut rest = word.trim_end_matches(' ');
        let break_after = |rest: &str| {
            let mut hyphens = rest.match_indices('-').map(|(at, _)| at + 1);
            hyphens.find(|at| {
                let next = rest[*at..].chars().next();
                next.is_some_and(|next| !next.is_ascii_digit())
            })
        };
        while let Some(at) = break_after(rest) {
            let (part, after) = rest.split_at(at);
            parts.push((part, false));
            rest = after;
        }
        parts.push((rest, is_spaced));
    }
    parts
}

/// Spaced letters do not wrap by themselves, so a name that may wrap is laid out part by part.
fn weapon_name(name: String, fit: NameFit) -> Div {
    if fit != NameFit::Wrap {
        return spaced_truncated(name, WEAPON_TRACKING);
    }
    let parts = unbroken_parts(&name).into_iter().map(|(part, is_spaced)| {
        spaced_truncated(part.to_owned(), WEAPON_TRACKING)
            .when(is_spaced, |part| part.mr(WEAPON_SPACE))
    });
    let parts: Vec<_> = parts.collect();
    named(&name.into()).flex().flex_wrap().children(parts)
}

/// A skin's name in as many lines as a browser makes of it. It ends in a space, so that its last
/// line has the same room for words as the others.
fn wrapped_name(skin: &str) -> Div {
    named(&SharedString::from(skin.to_owned()))
        .whitespace_normal()
        .mr(-NAME_SPACE)
        .child(format!("{skin} "))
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
    use super::{split_item_name, unbroken_parts};

    #[test]
    fn lines_break_after_spaces_and_hyphens_but_not_before_a_number() {
        let parts = |name| {
            let parts = unbroken_parts(name).into_iter();
            parts.map(|(part, _)| part).collect::<Vec<_>>()
        };
        assert_eq!(parts("Heat (Well-Worn)"), ["Heat", "(Well-", "Worn)"]);
        assert_eq!(parts("CZ75-AUTO"), ["CZ75-", "AUTO"]);
        assert_eq!(parts("UMP-45"), ["UMP-45"]);
        assert_eq!(
            unbroken_parts("A B-C"),
            [("A", true), ("B-", false), ("C", false)]
        );
    }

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
