use image::imageops::replace;
use image::{Rgba, RgbaImage};

/// Edges are smoothed differently by every renderer, so a channel may be this far off.
const TOLERANCE: u8 = 32;
const GAP: u32 = 8;
const GAP_COLOR: Rgba<u8> = Rgba([255, 0, 255, 255]);
const DIFFERENCE: Rgba<u8> = Rgba([230, 0, 40, 255]);
/// How far the picture under the differences fades to white.
const FADE: u8 = 4;

pub struct Comparison {
    /// The reference, the app, and the app faded with what differs in red.
    pub sheet: RgbaImage,
    /// Of all pixels.
    pub percent: f64,
}

fn differs(reference: Option<&Rgba<u8>>, ours: Option<&Rgba<u8>>) -> bool {
    let (Some(reference), Some(ours)) = (reference, ours) else {
        return true;
    };
    let mut channels = reference.0.iter().zip(ours.0);
    channels.any(|(reference, ours)| reference.abs_diff(ours) > TOLERANCE)
}

fn fade(channel: u8) -> u8 {
    u8::MAX - (u8::MAX - channel) / FADE
}

pub fn compare(reference: &RgbaImage, ours: &RgbaImage) -> Comparison {
    let width = reference.width().max(ours.width());
    let height = reference.height().max(ours.height());
    let mut count = 0_u32;
    let differences = RgbaImage::from_fn(width, height, |x, y| {
        let pixel = ours.get_pixel_checked(x, y);
        if differs(reference.get_pixel_checked(x, y), pixel) {
            count += 1;
            return DIFFERENCE;
        }
        pixel.map_or(DIFFERENCE, |Rgba([r, g, b, a])| {
            Rgba([fade(*r), fade(*g), fade(*b), *a])
        })
    });
    let mut sheet = RgbaImage::from_pixel(3 * width + 2 * GAP, height, GAP_COLOR);
    for (index, picture) in (0_u32..).zip([reference, ours, &differences]) {
        replace(&mut sheet, picture, (index * (width + GAP)).into(), 0);
    }
    Comparison {
        sheet,
        percent: 100.0 * f64::from(count) / f64::from(width * height),
    }
}
