//! Item pictures, fetched once per size and kept as pixels.

use super::host;
use futures::channel::oneshot;
use gpui::{App, Asset, RenderImage, SharedString};
use image::{Frame, RgbaImage};
use oi_core::storage::config::storage_api;
use std::sync::Arc;
use url::form_urlencoded;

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

/// A picture as it is drawn: its address, its side in device pixels, and the theme's tone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PictureSource {
    pub url: SharedString,
    pub side: u32,
    pub is_dark: bool,
}

impl PictureSource {
    /// Where this app's own server passes the picture on. The browser may only read the pixels
    /// of pictures from its own origin.
    pub fn path(&self) -> String {
        let query: String = form_urlencoded::Serializer::new(String::new())
            .append_pair("url", &self.url)
            .finish();
        format!("{}?{query}", storage_api::IMAGE)
    }

    /// The largest size with the picture's proportions that fits the square, and its offset.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "sizes of thumbnails"
    )]
    pub fn fit(&self, width: u32, height: u32) -> Placement {
        let side = self.side as f32;
        let scale = side / width.max(height).max(1) as f32;
        let scaled = |length: u32| ((length as f32 * scale).round() as u32).clamp(1, self.side);
        let (width, height) = (scaled(width), scaled(height));
        Placement {
            x: (self.side - width) / 2,
            y: (self.side - height) / 2,
            width,
            height,
        }
    }

    /// GPUI's picture of these pixels, which are the square of [`Self::side`] in RGBA order.
    pub fn render(&self, mut pixels: Vec<u8>) -> Result<Arc<RenderImage>, PictureError> {
        for pixel in pixels.as_chunks_mut::<4>().0 {
            if self.is_dark {
                for channel in &mut pixel[..3] {
                    *channel = dark_tone(*channel);
                }
            }
            // GPUI wants blue first.
            pixel.swap(0, 2);
        }
        let buffer = RgbaImage::from_raw(self.side, self.side, pixels)
            .ok_or_else(|| PictureError::new("the picture has the wrong size"))?;
        Ok(Arc::new(RenderImage::new(vec![Frame::new(buffer)])))
    }
}

/// Where a picture goes in its square, in device pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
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
            url: "https://cdn.steamstatic.com/a b.png?x=1&y=2".into(),
            side,
            is_dark,
        }
    }

    #[test]
    fn the_address_is_one_escaped_parameter() {
        assert_eq!(
            source(34, false).path(),
            "/api/image?url=https%3A%2F%2Fcdn.steamstatic.com%2Fa+b.png%3Fx%3D1%26y%3D2"
        );
    }

    #[test]
    fn a_picture_keeps_its_proportions_and_sits_in_the_middle() {
        let wide = source(34, false).fit(256, 192);
        assert_eq!((wide.width, wide.height, wide.x, wide.y), (34, 26, 0, 4));
        let tall = source(100, false).fit(50, 200);
        assert_eq!((tall.width, tall.height, tall.x, tall.y), (25, 100, 37, 0));
    }

    #[test]
    fn pixels_become_blue_first_and_dark_mode_softens_them() {
        let bytes = |is_dark| {
            let picture = source(1, is_dark).render(vec![255, 100, 0, 128]).unwrap();
            picture.as_bytes(0).unwrap().to_vec()
        };
        assert_eq!(bytes(false), [0, 100, 255, 128]);
        // contrast(0.82) then brightness(1.13), as the browser's filter does it.
        assert_eq!(bytes(true), [26, 119, 255, 128]);
        assert!(source(2, false).render(vec![0; 4]).is_err());
    }
}
