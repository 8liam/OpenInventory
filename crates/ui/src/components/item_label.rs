use super::item_thumb::ItemThumb;
use super::spaced_text::spaced;
use super::text::{paragraph, truncated};
use crate::theme::colors;
use gpui::{App, Div, Pixels, SharedString, div, prelude::*, px};

const NAME_SEPARATOR: &str = " | ";
const WEAPON_SIZE: Pixels = px(11.0);
/// `tracking-wide`.
const WEAPON_TRACKING: f32 = 0.025;
const NAME_LINE: Pixels = px(16.0);
const CLAMPED_LINES: usize = 2;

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

/// What a label shows of an item.
#[derive(Clone)]
pub struct Item {
    pub name: SharedString,
    pub image_url: Option<SharedString>,
    pub rarity: Option<SharedString>,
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
    let (weapon, skin) = split_item_name(&item.name);
    let skin: SharedString = skin.to_owned().into();
    let weapon = weapon.filter(|weapon| !weapon.is_empty()).map(|weapon| {
        spaced(weapon.to_uppercase(), WEAPON_TRACKING)
            .mb(px(2.0))
            .overflow_hidden()
            .text_size(WEAPON_SIZE)
            .line_height(WEAPON_SIZE)
            .text_color(colors(cx).muted_foreground)
    });
    let skin = match fit {
        NameFit::Single => truncated(skin),
        NameFit::Double => paragraph(skin, None).line_clamp(CLAMPED_LINES),
        NameFit::Wrap => paragraph(skin, None),
    };
    div()
        .flex()
        .min_w(px(0.0))
        .items_center()
        .gap(px(12.0))
        .child(ItemThumb {
            url: item.image_url,
            rarity: item.rarity,
            side,
        })
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .children(weapon)
                .child(skin.line_height(NAME_LINE)),
        )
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
