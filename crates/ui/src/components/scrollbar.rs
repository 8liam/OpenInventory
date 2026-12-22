//! GPUI scrolls but shows no scrollbar, so long lists draw this one.

use crate::theme::colors;
use gpui::{
    App, Bounds, Canvas, DispatchPhase, Hitbox, HitboxBehavior, ListState, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollHandle, Size, Window,
    canvas, fill, point, prelude::*, px, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// The strip that takes the pointer; the thumb is drawn in the middle of it.
pub const WIDTH: f32 = 15.0;
const THUMB_WIDTH: Pixels = px(7.0);
const THUMB_MARGIN: Pixels = px(3.0);
const SHORTEST_THUMB: Pixels = px(28.0);
const OPACITY: f32 = 0.35;
const HELD_OPACITY: f32 = 0.7;

/// What a scrollbar moves.
#[derive(Clone)]
pub enum ScrollArea {
    Handle(ScrollHandle),
    List(ListState),
}

impl ScrollArea {
    /// How far down it is, and how far it goes.
    pub(super) fn position(&self) -> (Pixels, Pixels) {
        let (offset, most) = match self {
            Self::Handle(handle) => (handle.offset(), handle.max_offset()),
            Self::List(list) => (
                list.scroll_px_offset_for_scrollbar(),
                list.max_offset_for_scrollbar(),
            ),
        };
        (-offset.y, most.y)
    }

    /// The place in the window its content shows in.
    pub(super) fn viewport(&self) -> Bounds<Pixels> {
        match self {
            Self::Handle(handle) => handle.bounds(),
            Self::List(list) => list.viewport_bounds(),
        }
    }

    /// Scrolls on by `way`, or as far as it goes. Returns how far it went.
    pub(super) fn scroll_by(&self, way: Point<Pixels>) -> Point<Pixels> {
        match self {
            Self::Handle(handle) => {
                let (before, most) = (handle.offset(), handle.max_offset());
                let after = point(
                    (before.x - way.x).clamp(-most.x, px(0.0)),
                    (before.y - way.y).clamp(-most.y, px(0.0)),
                );
                handle.set_offset(after);
                before - after
            }
            // Before a list that was sent to a row is drawn, its place is a guess that may lie past
            // its end. Setting it once more would clamp it, and lose the row.
            Self::List(_) if way.y == px(0.0) => Point::default(),
            Self::List(_) => {
                let (before, _) = self.position();
                self.scroll_to(before + way.y);
                let (after, _) = self.position();
                point(px(0.0), after - before)
            }
        }
    }

    pub(super) fn scroll_to(&self, top: Pixels) {
        let (_, most) = self.position();
        let offset = point(px(0.0), -top.clamp(px(0.0), most.max(px(0.0))));
        match self {
            Self::Handle(handle) => handle.set_offset(offset),
            Self::List(list) => list.set_offset_from_scrollbar(offset),
        }
    }
}

/// How far below the top of the thumb the pointer holds it, while it does.
#[derive(Clone, Default)]
pub struct Grip(Rc<Cell<Option<Pixels>>>);

impl Grip {
    fn take(&self, at: Pixels, area: &ScrollArea) {
        if let ScrollArea::List(list) = area {
            // Rows that are measured on the way must not move the thumb under the pointer.
            list.scrollbar_drag_started();
        }
        self.0.set(Some(at));
    }

    fn release(&self, area: &ScrollArea) {
        if let ScrollArea::List(list) = area {
            list.scrollbar_drag_ended();
        }
        self.0.set(None);
    }
}

/// The thumb along a track, and the way back from its place to the content's.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Thumb {
    top: Pixels,
    length: Pixels,
    /// How far the thumb can go, and what that is in the content.
    travel: Pixels,
    most: Pixels,
}

impl Thumb {
    /// `None` when everything fits.
    fn new(track: Pixels, offset: Pixels, most: Pixels) -> Option<Self> {
        if most <= px(0.0) || track <= px(0.0) {
            return None;
        }
        let length = (track * (track / (track + most)))
            .max(SHORTEST_THUMB)
            .min(track);
        let travel = track - length;
        Some(Self {
            top: travel * (offset / most).clamp(0.0, 1.0),
            length,
            travel,
            most,
        })
    }

    /// Where the content is once the thumb's top is at `top`.
    fn offset_at(self, top: Pixels) -> Pixels {
        if self.travel <= px(0.0) {
            return px(0.0);
        }
        self.most * (top / self.travel).clamp(0.0, 1.0)
    }
}

/// The scrollbar of `area`, as high as its parent. Put it after the list, which has to be laid out
/// first.
pub fn scrollbar(area: ScrollArea, grip: Grip) -> Canvas<Hitbox> {
    let strip = |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    };
    canvas(strip, move |bounds, hitbox, window, cx| {
        let (offset, most) = area.position();
        let Some(thumb) = Thumb::new(bounds.size.height, offset, most) else {
            return;
        };
        let held = grip.0.get().is_some();
        paint(bounds, thumb, held, window, cx);
        listen(
            area,
            grip,
            Strip {
                bounds,
                thumb,
                hitbox,
            },
            window,
        );
    })
    .w(px(WIDTH))
    .h_full()
}

fn paint(bounds: Bounds<Pixels>, thumb: Thumb, held: bool, window: &mut Window, cx: &App) {
    let opacity = if held { HELD_OPACITY } else { OPACITY };
    let color = colors(cx).muted_foreground.opacity(opacity);
    let place = Bounds {
        origin: point(
            bounds.center().x - THUMB_WIDTH / 2.0,
            bounds.top() + thumb.top + THUMB_MARGIN,
        ),
        size: size(THUMB_WIDTH, thumb.length - THUMB_MARGIN * 2.0),
    };
    let Size { width, .. } = place.size;
    window.paint_quad(fill(place, color).corner_radii(width / 2.0));
}

struct Strip {
    bounds: Bounds<Pixels>,
    thumb: Thumb,
    hitbox: Hitbox,
}

fn listen(area: ScrollArea, grip: Grip, strip: Strip, window: &mut Window) {
    let Strip {
        bounds,
        thumb,
        hitbox,
    } = strip;
    let view = window.current_view();
    let (pressed, let_go) = ((area.clone(), grip.clone()), (area.clone(), grip.clone()));
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        let is_ours = event.button == MouseButton::Left && hitbox.is_hovered(window);
        if phase != DispatchPhase::Bubble || !is_ours {
            return;
        }
        let (area, grip) = &pressed;
        let at = event.position.y - bounds.top() - thumb.top;
        if at >= px(0.0) && at <= thumb.length {
            grip.take(at, area);
        } else {
            // Beside the thumb: bring its middle under the pointer.
            let middle = thumb.length / 2.0;
            grip.take(middle, area);
            area.scroll_to(thumb.offset_at(event.position.y - bounds.top() - middle));
        }
        cx.stop_propagation();
        window.prevent_default();
        cx.notify(view);
    });
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        let Some(at) = grip.0.get().filter(|_| phase == DispatchPhase::Capture) else {
            return;
        };
        area.scroll_to(thumb.offset_at(event.position.y - bounds.top() - at));
        cx.notify(view);
    });
    window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
        let (area, grip) = &let_go;
        if grip.0.get().is_some() {
            grip.release(area);
            cx.notify(view);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thumb_is_the_part_of_the_content_in_view() {
        assert_eq!(Thumb::new(px(400.0), px(0.0), px(0.0)), None);
        let half = Thumb::new(px(400.0), px(200.0), px(400.0));
        let half = half.expect("the content is twice as high");
        assert_eq!((half.top, half.length), (px(100.0), px(200.0)));
        assert_eq!(half.offset_at(px(200.0)), px(400.0));
        assert_eq!(half.offset_at(px(-50.0)), px(0.0));
    }

    #[test]
    fn a_very_long_list_still_has_a_thumb_to_hold() {
        let thumb = Thumb::new(px(400.0), px(800_000.0), px(800_000.0));
        let thumb = thumb.expect("most of it is out of view");
        assert_eq!((thumb.top, thumb.length), (px(372.0), px(28.0)));
        assert_eq!(thumb.offset_at(px(372.0)), px(800_000.0));
    }
}
