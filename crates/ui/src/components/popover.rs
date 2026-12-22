use super::bring_into_view::keeps_page_still;
use gpui::{
    Anchor, AnchoredPositionMode, Bounds, Deferred, IntoElement, Pixels, Size, anchored, deferred,
    point, prelude::*, px,
};

pub const WINDOW_MARGIN: Pixels = px(8.0);
/// Between the button and its panel.
pub const GAP: Pixels = px(6.0);
/// With the selects, above the page.
const PRIORITY: usize = 1;

/// `panel` under the button it belongs to, with their right edges in line. It is placed by the
/// button in this frame, so its parent has to start where the button does.
pub fn below(button: Size<Pixels>, panel: impl InteractiveElement + IntoElement) -> Deferred {
    let button = Bounds {
        origin: point(px(0.0), px(0.0)),
        size: button,
    };
    let place = anchored()
        .anchor(Anchor::TopRight)
        .position_mode(AnchoredPositionMode::Local)
        .attach(button, Anchor::BottomRight)
        .offset(point(px(0.0), GAP))
        .snap_to_window_with_margin(WINDOW_MARGIN)
        .child(keeps_page_still(panel));
    deferred(place).with_priority(PRIORITY)
}
