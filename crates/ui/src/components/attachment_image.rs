use super::icon::icon;
use super::item_thumb::device_pixels;
use crate::assets::icons;
use crate::platform::{Picture, PictureSource};
use crate::theme::colors;
use gpui::{App, Role, SharedString, Window, div, img, prelude::*, px};

/// The icon's share of the placeholder's side.
const ICON_SHARE: f32 = 0.6;

/// A sticker's or charm's picture. One that does not load leaves a box of the same size with the
/// same name.
#[derive(IntoElement)]
pub struct AttachmentImage {
    pub url: SharedString,
    pub name: SharedString,
    pub side: f32,
}

impl RenderOnce for AttachmentImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = device_pixels(px(self.side), window.scale_factor());
        let source = PictureSource {
            url: self.url,
            width: side,
            height: side,
            is_dark: false,
        };
        let colors = colors(cx);
        let name = self.name.clone();
        let place = div()
            .id("picture")
            .debug_selector(move || format!("text:{name}"))
            .role(Role::Image)
            .aria_label(self.name)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.side));
        match window.use_asset::<Picture>(&source, cx) {
            Some(Ok(picture)) => place.child(img(picture).size(px(self.side))),
            Some(Err(_)) => place
                .rounded_sm()
                .border_1()
                .border_dashed()
                .border_color(colors.border)
                .child(icon(
                    icons::IMAGE_OFF,
                    (self.side * ICON_SHARE).round(),
                    colors.muted_foreground,
                )),
            None => place,
        }
    }
}
