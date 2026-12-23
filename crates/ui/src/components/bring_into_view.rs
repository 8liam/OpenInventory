//! Scrolls what the keyboard reaches into view, which a browser does by itself.
//!
//! An action goes from the focus outwards. The first element on its way says where it is, and every
//! area that scrolls after that moves as far as it takes to show that place.

use super::scrollbar::ScrollArea;
use gpui::{
    App, Axis, Bounds, Global, InteractiveElement, Pixels, Point, Window, actions, canvas, point,
    prelude::*, px,
};
use std::cell::Cell;
use std::rc::Rc;

actions!(openinventory, [BringIntoView]);

/// The ring around a focused element, which has to be in view too.
const RING: Pixels = px(4.0);

/// The place in the window that is to be seen, moved along with what scrolled so far.
#[derive(Default)]
struct Wanted(Option<Bounds<Pixels>>);

impl Global for Wanted {}

/// Brings the focused element into view once it is drawn. What moves inside the focused element, like
/// the row of a table that the keyboard is on, needs this too.
pub fn bring_focus_into_view(window: &Window, cx: &mut App) {
    window.defer(cx, |window, cx| {
        cx.set_global(Wanted(None));
        if let Some(focus) = window.focused(cx) {
            focus.dispatch_action(&BringIntoView, window, cx);
        }
    });
}

/// Says where the focus is, unless something nearer to it did. For handlers of [`BringIntoView`].
pub fn offer(place: Bounds<Pixels>, cx: &mut App) {
    cx.propagate();
    cx.default_global::<Wanted>().0.get_or_insert(place);
}

/// Brings `element` into view while the focus is in it.
pub fn shown_on_focus<E: InteractiveElement + ParentElement>(element: E) -> E {
    let place = Rc::new(Cell::new(Bounds::default()));
    let measure = {
        let place = Rc::clone(&place);
        canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| {})
    };
    element
        .child(measure.absolute().inset_0())
        .on_action(move |_: &BringIntoView, _, cx| offer(place.get().dilate(RING), cx))
}

/// Has `element`, which scrolls `area` along `axis`, follow the focus inside it.
pub fn follows_focus<E: InteractiveElement>(element: E, area: ScrollArea, axis: Axis) -> E {
    element.on_action(move |_: &BringIntoView, window, cx| {
        cx.propagate();
        let Some(mut place) = cx.default_global::<Wanted>().0 else {
            return;
        };
        let moved = area.scroll_by(way(place, area.viewport(), axis));
        if moved != Point::default() {
            place.origin -= moved;
            cx.set_global(Wanted(Some(place)));
            window.refresh();
        }
    })
}

/// For a panel above the page. Scrolling the page would not bring it into view.
pub fn keeps_page_still<E: InteractiveElement>(panel: E) -> E {
    panel.on_action(|_: &BringIntoView, _, _| {})
}

fn way(place: Bounds<Pixels>, view: Bounds<Pixels>, axis: Axis) -> Point<Pixels> {
    let across = |bounds: Bounds<Pixels>| (bounds.left(), bounds.right());
    let down = |bounds: Bounds<Pixels>| (bounds.top(), bounds.bottom());
    match axis {
        Axis::Horizontal => point(distance(across(place), across(view)), px(0.0)),
        Axis::Vertical => point(px(0.0), distance(down(place), down(view))),
    }
}

/// How far to scroll on along one axis, by Chromium's rules: what is out of view goes to the middle,
/// and what is cut off to the edge that cuts it off.
fn distance((start, end): (Pixels, Pixels), (first, last): (Pixels, Pixels)) -> Pixels {
    let is_longer = end - start > last - first;
    if end <= first || start >= last {
        if is_longer {
            start - first
        } else {
            (start + end - first - last) / 2.0
        }
    } else if (start < first) == (end > last) {
        px(0.0)
    } else if (start < first) == is_longer {
        end - last
    } else {
        start - first
    }
}

#[cfg(test)]
mod tests {
    use super::distance;
    use gpui::px;

    fn scrolls(start: f32, end: f32) -> f32 {
        distance((px(start), px(end)), (px(100.0), px(300.0))).into()
    }

    #[test]
    fn what_is_in_view_stays_where_it_is() {
        assert_eq!(scrolls(100.0, 300.0), 0.0);
        assert_eq!(scrolls(150.0, 160.0), 0.0);
        assert_eq!(scrolls(50.0, 350.0), 0.0, "it fills the view");
    }

    #[test]
    fn what_is_out_of_view_goes_to_the_middle() {
        assert_eq!(scrolls(400.0, 440.0), 220.0);
        assert_eq!(scrolls(20.0, 60.0), -160.0);
        assert_eq!(scrolls(300.0, 340.0), 120.0, "it only touches the edge");
    }

    #[test]
    fn what_is_cut_off_goes_to_that_edge() {
        assert_eq!(scrolls(280.0, 320.0), 20.0);
        assert_eq!(scrolls(80.0, 120.0), -20.0);
    }

    #[test]
    fn of_what_is_longer_than_the_view_the_near_end_shows() {
        assert_eq!(scrolls(400.0, 900.0), 300.0);
        assert_eq!(scrolls(250.0, 900.0), 150.0);
        assert_eq!(scrolls(-400.0, 150.0), -150.0);
    }
}
