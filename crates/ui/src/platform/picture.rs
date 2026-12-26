//! Item pictures, fetched once per size and kept as pixels for as long as
//! [`PictureCache`](super::PictureCache) has room.

use super::host;
use futures::channel::oneshot;
use gpui::{App, Asset, RenderImage, SharedString};
use image::imageops::{FilterType, overlay};
use image::{DynamicImage, Frame, RgbaImage};
use std::sync::Arc;

/// `--thumb-art-tone` of the dark theme: a little less contrast, a little brighter.
const DARK_CONTRAST: f32 = 0.82;
const DARK_BRIGHTNESS: f32 = 1.13;
const MIDDLE: f32 = 127.5;

/// Why there is no picture. The interface only shows that there is none.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct PictureError(pub SharedString);

impl PictureError {
    pub fn new(cause: impl std::fmt::Display) -> Self {
        Self(cause.to_string().into())
    }
}

/// A picture as it is drawn: its address, the box it goes in, in device pixels, and the theme's
/// tone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PictureSource {
    pub url: SharedString,
    pub width: u32,
    pub height: u32,
    pub is_dark: bool,
}

impl PictureSource {
    /// The largest size with the picture's proportions that fits the box, and its offset.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "sizes of thumbnails"
    )]
    fn fit(&self, width: u32, height: u32) -> Placement {
        let share = |room: u32, length: u32| room as f32 / length.max(1) as f32;
        let scale = share(self.width, width).min(share(self.height, height));
        let scaled =
            |length: u32, room: u32| ((length as f32 * scale).round() as u32).clamp(1, room.max(1));
        let (width, height) = (scaled(width, self.width), scaled(height, self.height));
        Placement {
            x: self.width.saturating_sub(width) / 2,
            y: self.height.saturating_sub(height) / 2,
            width,
            height,
        }
    }

    /// `picture` in the middle of its box, in the theme's tone, as GPUI wants it.
    pub fn render(&self, picture: &DynamicImage) -> Arc<RenderImage> {
        let place = self.fit(picture.width(), picture.height());
        let small = picture.resize_exact(place.width, place.height, FilterType::Triangle);
        let mut canvas = RgbaImage::new(self.width, self.height);
        overlay(
            &mut canvas,
            &small.to_rgba8(),
            place.x.into(),
            place.y.into(),
        );
        for pixel in canvas.as_chunks_mut::<4>().0 {
            if self.is_dark {
                for channel in &mut pixel[..3] {
                    *channel = dark_tone(*channel);
                }
            }
            // GPUI wants blue first.
            pixel.swap(0, 2);
        }
        Arc::new(RenderImage::new(vec![Frame::new(canvas)]))
    }
}

/// Where a picture goes in its box, in device pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Placement {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to a byte"
)]
fn dark_tone(channel: u8) -> u8 {
    let contrasted = ((f32::from(channel) - MIDDLE) * DARK_CONTRAST + MIDDLE).clamp(0.0, 255.0);
    (contrasted * DARK_BRIGHTNESS).round().clamp(0.0, 255.0) as u8
}

/// The pictures GPUI has loaded, by [`PictureSource`].
pub enum Picture {}

impl Asset for Picture {
    type Source = PictureSource;
    type Output = Result<Arc<RenderImage>, PictureError>;

    fn load(
        source: PictureSource,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        // The host's work is tied to this thread, but GPUI wants to be able to move the wait.
        let (sender, receiver) = oneshot::channel();
        let picture = host(cx).picture(source);
        cx.spawn(async move |_| {
            // Nobody waits for it once the app is closing.
            let _ = sender.send(picture.await);
        })
        .detach();
        async move {
            receiver
                .await
                .unwrap_or_else(|_| Err(PictureError::new("the picture was not loaded")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(side: u32, is_dark: bool) -> PictureSource {
        PictureSource {
            url: "https://cdn.steamstatic.com/a.png".into(),
            width: side,
            height: side,
            is_dark,
        }
    }

    #[test]
    fn a_picture_keeps_its_proportions_and_sits_in_the_middle() {
        let wide = source(34, false).fit(256, 192);
        assert_eq!((wide.width, wide.height, wide.x, wide.y), (34, 26, 0, 4));
        let tall = source(100, false).fit(50, 200);
        assert_eq!((tall.width, tall.height, tall.x, tall.y), (25, 100, 37, 0));
        let card = PictureSource {
            width: 128,
            height: 90,
            ..source(1, false)
        };
        let card = card.fit(512, 384);
        assert_eq!((card.width, card.height, card.x, card.y), (120, 90, 4, 0));
    }

    #[test]
    fn pixels_become_blue_first_and_dark_mode_softens_them() {
        let orange = RgbaImage::from_pixel(1, 1, image::Rgba([255, 100, 0, 128]));
        let bytes = |is_dark| {
            let picture = source(1, is_dark).render(&orange.clone().into());
            picture.as_bytes(0).unwrap().to_vec()
        };
        assert_eq!(bytes(false), [0, 100, 255, 128]);
        // contrast(0.82) then brightness(1.13), as the CSS filter does it.
        assert_eq!(bytes(true), [26, 119, 255, 128]);
    }

    #[test]
    fn a_wide_picture_leaves_clear_bands_above_and_below() {
        let red = RgbaImage::from_pixel(8, 4, image::Rgba([255, 0, 0, 255]));
        let picture = source(4, false).render(&red.into());
        let rows: Vec<_> = picture.as_bytes(0).unwrap().chunks(16).collect();
        assert_eq!((rows[0], rows[3]), ([0; 16].as_slice(), [0; 16].as_slice()));
        assert_eq!(rows[1], [0, 0, 255, 255].repeat(4));
        assert_eq!(rows[1], rows[2]);
    }
}
