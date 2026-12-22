use super::icon::icon;
use super::skeleton::Skeleton;
use crate::assets::icons;
use crate::platform::{Picture, PictureSource};
use crate::theme::{Theme, colors};
use gpui::{AnyElement, App, Pixels, SharedString, Window, div, img, prelude::*, px};

/// The pattern behind the picture is never drawn smaller than this.
const PATTERN_SIDE: f32 = 72.0;
const PATTERN_OPACITY: f32 = 0.5;
const BORDER: f32 = 1.0;
const PADDING: f32 = 2.0;
const RARITY_HEIGHT: Pixels = px(2.0);
/// The part of the side the "no picture" icon takes.
const FALLBACK_SHARE: f32 = 0.4;
const PLACEHOLDER_OPACITY: f32 = 0.6;

/// An item's picture on its tinted square, with the rarity as a 2px key along the bottom edge.
#[derive(IntoElement)]
pub struct ItemThumb {
    pub url: Option<SharedString>,
    pub rarity: Option<SharedString>,
    pub side: f32,
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a thumbnail's side in device pixels"
)]
fn device_pixels(side: f32, scale: f32) -> u32 {
    (side * scale).round().max(1.0) as u32
}

/// The picture at `url`, `side` wide. While it loads, and when there is none, something else fills
/// a square of `room`.
pub fn picture(
    url: SharedString,
    side: f32,
    room: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let source = PictureSource {
        url,
        side: device_pixels(side, window.scale_factor()),
        is_dark: cx.global::<Theme>().is_dark(),
    };
    match window.use_asset::<Picture>(&source, cx) {
        Some(Ok(picture)) => img(picture).size(px(side)).into_any_element(),
        Some(Err(_)) => icon(
            icons::IMAGE_OFF,
            room * FALLBACK_SHARE,
            colors(cx).muted_foreground,
        )
        .into_any_element(),
        None => Skeleton::of(window, cx)
            .block(px(room), px(room))
            .opacity(PLACEHOLDER_OPACITY)
            .into_any_element(),
    }
}

impl RenderOnce for ItemThumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let border = theme.colors.border;
        let tint = theme.thumb_colors(self.rarity.as_deref());
        let inner = self.side - 2.0 * BORDER;
        let pattern = inner.max(PATTERN_SIDE);
        let picture_side = inner - 2.0 * PADDING;
        let url = self.url.filter(|url| !url.is_empty());
        let picture = url.map(|url| picture(url, picture_side, inner, window, cx));
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.side))
            .overflow_hidden()
            .rounded_sm()
            .border(px(BORDER))
            .border_color(border)
            .bg(tint.base)
            .child(
                icon(
                    icons::TOPOGRAPHY,
                    pattern,
                    tint.lines.opacity(PATTERN_OPACITY),
                )
                .absolute()
                .top(px((inner - pattern) / 2.0))
                .left(px((inner - pattern) / 2.0)),
            )
            .when_some(tint.rarity, |thumb, rarity| {
                let key = div().absolute().bottom_0().left_0().right_0();
                thumb.child(key.h(RARITY_HEIGHT).bg(rarity))
            })
            .children(picture)
    }
}
