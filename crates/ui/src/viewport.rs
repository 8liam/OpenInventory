//! Which layout fits the window. The widths are the design's breakpoints.

use gpui::{Pixels, Window, px};

const SMALL: Pixels = px(640.0);
const MEDIUM: Pixels = px(768.0);
const LARGE: Pixels = px(1024.0);
const EXTRA_LARGE: Pixels = px(1280.0);
/// Below these, the tab bar's labels and the header's logo step down.
const TINY: Pixels = px(380.0);
const TINIEST: Pixels = px(360.0);

pub const SIDEBAR_WIDTH: Pixels = px(224.0);
const NARROW_PADDING: Pixels = px(16.0);
const WIDE_PADDING: Pixels = px(24.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    width: Pixels,
}

impl Viewport {
    pub fn of(window: &Window) -> Self {
        Self::new(window.viewport_size().width)
    }

    pub const fn new(width: Pixels) -> Self {
        Self { width }
    }

    /// Tables instead of lists.
    pub fn is_small_up(self) -> bool {
        self.width >= SMALL
    }

    /// The sidebar instead of the header and the tab bar.
    pub fn is_medium_up(self) -> bool {
        self.width >= MEDIUM
    }

    /// Panels side by side.
    pub fn is_large_up(self) -> bool {
        self.width >= LARGE
    }

    /// Panels side by side that need more room.
    pub fn is_extra_large_up(self) -> bool {
        self.width >= EXTRA_LARGE
    }

    pub fn is_tiny(self) -> bool {
        self.width <= TINY
    }

    pub fn is_tiniest(self) -> bool {
        self.width <= TINIEST
    }

    pub fn page_padding(self) -> Pixels {
        if self.is_medium_up() {
            WIDE_PADDING
        } else {
            NARROW_PADDING
        }
    }

    /// Where the page's own content starts.
    pub fn content_left(self) -> Pixels {
        let sidebar = if self.is_medium_up() {
            SIDEBAR_WIDTH
        } else {
            px(0.0)
        };
        sidebar + self.page_padding()
    }

    /// How wide the page's own content is. Known without measuring, so a chart is right in its
    /// first frame.
    pub fn content_width(self) -> Pixels {
        (self.width - self.content_left() - self.page_padding()).max(px(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_content_is_what_the_sidebar_and_the_padding_leave() {
        let width = |width| Viewport::new(px(width)).content_width();
        assert_eq!(width(1440.0), px(1168.0));
        assert_eq!(width(1024.0), px(752.0));
        assert_eq!(width(768.0), px(496.0));
        assert_eq!(width(767.0), px(735.0));
        assert_eq!(width(390.0), px(358.0));
    }
}
