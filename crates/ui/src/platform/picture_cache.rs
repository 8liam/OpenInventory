//! Keeps the pictures in memory under a limit. GPUI holds on to every asset it has loaded until it is
//! told to let go, so a walk through a large inventory would keep the pixels of each item it passed.

use super::{Picture, PictureError, PictureSource};
use gpui::{App, Global, RenderImage, Window};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

const BYTES_PER_PIXEL: u64 = 4;
/// Some 540 cards on a screen with two pixels to a point. A window shows a few dozen, so what is on
/// screen is never let go.
const LIMIT_BYTES: u64 = 96 * 1024 * 1024;

/// Which pictures are in memory, and which of them were drawn last.
pub struct PictureCache {
    limit: u64,
    bytes: u64,
    /// Counts up with every picture drawn.
    clock: u64,
    last_drawn: HashMap<PictureSource, u64>,
    by_age: BTreeMap<u64, PictureSource>,
}

impl Global for PictureCache {}

impl Default for PictureCache {
    fn default() -> Self {
        Self::with_limit(LIMIT_BYTES)
    }
}

impl PictureCache {
    pub fn with_limit(limit: u64) -> Self {
        Self {
            limit,
            bytes: 0,
            clock: 0,
            last_drawn: HashMap::new(),
            by_age: BTreeMap::new(),
        }
    }

    /// Notes that `source` is drawn now. Returns what has to go for it, the oldest first.
    fn draw(&mut self, source: &PictureSource) -> Vec<PictureSource> {
        self.clock += 1;
        match self.last_drawn.insert(source.clone(), self.clock) {
            Some(before) => {
                self.by_age.remove(&before);
            }
            None => self.bytes += size_of_pixels(source),
        }
        self.by_age.insert(self.clock, source.clone());
        let mut dropped = Vec::new();
        // The one drawn now stays, however large it is.
        while self.bytes > self.limit && self.by_age.len() > 1 {
            let Some((_, oldest)) = self.by_age.pop_first() else {
                break;
            };
            self.last_drawn.remove(&oldest);
            self.bytes -= size_of_pixels(&oldest);
            dropped.push(oldest);
        }
        dropped
    }
}

fn size_of_pixels(source: &PictureSource) -> u64 {
    u64::from(source.width) * u64::from(source.height) * BYTES_PER_PIXEL
}

/// The picture, or nothing while it loads. The view that asks is drawn again once it is there. Use
/// this and not `use_asset`, which keeps every picture for as long as the app runs.
pub fn use_picture(
    source: &PictureSource,
    window: &mut Window,
    cx: &mut App,
) -> Option<Result<Arc<RenderImage>, PictureError>> {
    let picture = window.use_asset::<Picture>(source, cx);
    for old in cx.default_global::<PictureCache>().draw(source) {
        let pixels = cx.fetch_asset::<Picture>(&old);
        cx.remove_asset::<Picture>(&old);
        // The window has a copy for the graphics card.
        if let Some(Ok(pixels)) = pixels {
            cx.drop_image(pixels, Some(window));
        }
    }
    picture
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: u32 = 10;
    const ONE: u64 = 400;

    fn source(number: usize) -> PictureSource {
        PictureSource {
            url: format!("https://cdn.steamstatic.com/{number}.png").into(),
            width: SIDE,
            height: SIDE,
            is_dark: false,
        }
    }

    #[test]
    fn the_picture_drawn_longest_ago_goes_first() {
        let mut cache = PictureCache::with_limit(3 * ONE);
        for number in 0..3 {
            assert_eq!(cache.draw(&source(number)), []);
        }
        // Drawn again, so 1 is the oldest now.
        assert_eq!(cache.draw(&source(0)), []);
        assert_eq!(cache.draw(&source(3)), [source(1)]);
        assert_eq!(cache.draw(&source(4)), [source(2)]);
        assert_eq!(cache.bytes, 3 * ONE);
        assert_eq!(cache.by_age.len(), cache.last_drawn.len());
    }

    #[test]
    fn a_large_picture_pushes_out_several_and_stays_itself() {
        let mut cache = PictureCache::with_limit(3 * ONE);
        for number in 0..3 {
            cache.draw(&source(number));
        }
        let large = PictureSource {
            width: 10 * SIDE,
            ..source(9)
        };
        assert_eq!(cache.draw(&large), [source(0), source(1), source(2)]);
        assert_eq!(cache.draw(&large), []);
        assert_eq!(cache.draw(&source(0)), [large]);
        assert_eq!(cache.bytes, ONE);
    }
}
