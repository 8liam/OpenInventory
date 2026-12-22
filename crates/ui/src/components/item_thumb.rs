use super::icon::icon;
use super::skeleton::Skeleton;
use crate::assets::icons;
use crate::platform::{Picture, PictureSource};
use crate::theme::{Theme, ThumbColors, colors};
use gpui::{
    AnyElement, App, Pixels, SharedString, Size, Svg, Window, div, img, prelude::*, px, size,
};

/// The pattern behind the picture is never drawn smaller than this.
const PATTERN_SIDE: f32 = 72.0;
const PATTERN_OPACITY: f32 = 0.5;
const BORDER: f32 = 1.0;
const PADDING: f32 = 2.0;
const RARITY_HEIGHT: Pixels = px(2.0);
/// The part of the side the "no picture" icon takes.
const FALLBACK_SHARE: f32 = 0.4;
const PLACEHOLDER_OPACITY: f32 = 0.6;

const CARD_HEIGHT: f32 = 96.0;
/// The box of a card's picture. It is the same for every width of card, so a window that is being
/// resized does not ask for the pictures again and again.
const CARD_ART: (f32, f32) = (128.0, 90.0);
const SLOT_SIDE: f32 = 40.0;
const TILE_HEIGHT: f32 = 80.0;
/// The same for every width of tile, like [`CARD_ART`]. The narrowest tile has this much room.
const TILE_ART: (f32, f32) = (120.0, 74.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ThumbSize {
    Square(f32),
    /// As wide as the card it is in, and always as high.
    Card {
        width: f32,
    },
    /// In a slot of a trade-up, which has the frame and the rarity itself.
    Slot,
    /// Across the top of a trade-up's card, which has the rarity itself.
    Tile {
        width: f32,
    },
}

impl ThumbSize {
    fn outer(self) -> (f32, f32) {
        match self {
            Self::Square(side) => (side, side),
            Self::Card { width } => (width, CARD_HEIGHT),
            Self::Slot => (SLOT_SIDE, SLOT_SIDE),
            Self::Tile { width } => (width, TILE_HEIGHT),
        }
    }

    fn border(self) -> f32 {
        if self == Self::Slot { 0.0 } else { BORDER }
    }

    fn has_rarity_key(self) -> bool {
        matches!(self, Self::Square(_) | Self::Card { .. })
    }

    fn art(self) -> Size<Pixels> {
        let (width, height) = match self {
            Self::Square(side) => {
                let side = side - 2.0 * (BORDER + PADDING);
                (side, side)
            }
            Self::Card { .. } => CARD_ART,
            Self::Slot => (SLOT_SIDE - 2.0 * PADDING, SLOT_SIDE - 2.0 * PADDING),
            Self::Tile { .. } => TILE_ART,
        };
        size(px(width), px(height))
    }
}

/// An item's picture on its tinted box, with the rarity as a 2px key along the bottom edge.
#[derive(IntoElement)]
pub struct ItemThumb {
    pub url: Option<SharedString>,
    pub rarity: Option<SharedString>,
    pub size: ThumbSize,
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a thumbnail's length in device pixels"
)]
pub fn device_pixels(length: Pixels, scale: f32) -> u32 {
    (f32::from(length) * scale).round().max(1.0) as u32
}

/// The picture at `url`, fitted into `art`. While it loads, and when there is none, something else
/// fills `room`.
pub fn picture(
    url: SharedString,
    art: Size<Pixels>,
    room: Size<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let source = PictureSource {
        url,
        width: device_pixels(art.width, window.scale_factor()),
        height: device_pixels(art.height, window.scale_factor()),
        is_dark: cx.global::<Theme>().is_dark(),
    };
    match window.use_asset::<Picture>(&source, cx) {
        Some(Ok(picture)) => img(picture)
            .flex_none()
            .w(art.width)
            .h(art.height)
            .into_any_element(),
        Some(Err(_)) => icon(
            icons::IMAGE_OFF,
            f32::from(room.width.min(room.height)) * FALLBACK_SHARE,
            colors(cx).muted_foreground,
        )
        .into_any_element(),
        None => Skeleton::of(window, cx)
            .block(room.width, room.height)
            .opacity(PLACEHOLDER_OPACITY)
            .into_any_element(),
    }
}

/// The pattern behind a picture, over the whole of a box of this size.
pub fn backdrop(tint: ThumbColors, width: f32, height: f32) -> Svg {
    let side = width.max(height).max(PATTERN_SIDE);
    icon(icons::TOPOGRAPHY, side, tint.lines.opacity(PATTERN_OPACITY))
        .absolute()
        .top(px((height - side) / 2.0))
        .left(px((width - side) / 2.0))
}

impl RenderOnce for ItemThumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let border = theme.colors.border;
        let tint = theme.thumb_colors(self.rarity.as_deref());
        let (width, height) = self.size.outer();
        let border_width = self.size.border();
        let is_tile = matches!(self.size, ThumbSize::Tile { .. });
        let key = tint.rarity.filter(|_| self.size.has_rarity_key());
        let (inner_width, inner_height) = (width - 2.0 * border_width, height - 2.0 * border_width);
        let url = self.url.filter(|url| !url.is_empty());
        let art = self.size.art();
        let room = size(px(inner_width), px(inner_height));
        let picture = url.map(|url| picture(url, art, room, window, cx));
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(width))
            .h(px(height))
            .overflow_hidden()
            .when(!is_tile, Styled::rounded_sm)
            .border(px(border_width))
            .border_color(border)
            .bg(tint.base)
            .child(backdrop(tint, inner_width, inner_height))
            .when_some(key, |thumb, rarity| {
                let key = div().absolute().bottom_0().left_0().right_0();
                thumb.child(key.h(RARITY_HEIGHT).bg(rarity))
            })
            .children(picture)
    }
}
