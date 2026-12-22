use gpui::{Rgba, hsla};
use image::RgbaImage;
use sha1::{Digest, Sha1};

const HUES: u16 = 360;
const CARD_CENTER: (f32, f32) = (128.0, 96.0);
const CARD_HALF: (f32, f32) = (100.0, 60.0);
const CARD_RADIUS: f32 = 12.0;
const DOT_RADIUS: f32 = 24.0;
const DOT_OPACITY: f32 = 0.6;

/// How much of a pixel a shape covers whose edge is `distance` away, negative inside.
fn coverage(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

/// The picture the reference has for this address (`scripts/parity/shots/browser.ts`): a card whose
/// colour and dot depend on it, so a wrong picture shows.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "coordinates and channels of a small picture"
)]
pub fn placeholder(address: &str) -> RgbaImage {
    let hash = Sha1::digest(address.as_bytes());
    let digest = u32::from_be_bytes([0, hash[0], hash[1], hash[2]]);
    let hue = (digest % u32::from(HUES)) as f32 / f32::from(HUES);
    let card = Rgba::from(hsla(hue, 0.45, 0.55, 1.0));
    let dot = (60.0 + (digest % 136) as f32, CARD_CENTER.1);
    RgbaImage::from_fn(256, 192, |x, y| {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        let outside = (
            (x - CARD_CENTER.0).abs() - CARD_HALF.0 + CARD_RADIUS,
            (y - CARD_CENTER.1).abs() - CARD_HALF.1 + CARD_RADIUS,
        );
        let to_card = outside.0.max(0.0).hypot(outside.1.max(0.0))
            + outside.0.max(outside.1).min(0.0)
            - CARD_RADIUS;
        let to_dot = (x - dot.0).hypot(y - dot.1) - DOT_RADIUS;
        let white = coverage(to_dot) * DOT_OPACITY;
        let byte = |channel: f32| ((channel + (1.0 - channel) * white) * 255.0).round() as u8;
        let alpha = (coverage(to_card) * 255.0).round() as u8;
        image::Rgba([byte(card.r), byte(card.g), byte(card.b), alpha])
    })
}
