use super::bring_into_view::{BringIntoView, follows_focus, offer};
use super::button::outlined;
use super::scrollbar::ScrollArea;
use crate::theme::colors;
use gpui::{
    App, Axis, DispatchPhase, Div, KeyDownEvent, Pixels, Point, Role, ScrollEvent, ScrollHandle,
    SharedString, Stateful, Window, canvas, div, point, prelude::*, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// How far an arrow key scrolls.
const LINE: Pixels = px(40.0);
/// How much of the visible part Page Down moves on by.
const PAGE_SHARE: f32 = 0.875;
/// The key context of a text field, where these keys move the cursor.
const EDITOR: &str = "Input";

/// Where `key` scrolls to from `top`, the distance scrolled so far.
fn target(key: &str, top: Pixels, page: Pixels, end: Pixels) -> Option<Pixels> {
    let target = match key {
        "down" => top + LINE,
        "up" => top - LINE,
        "pagedown" => top + page * PAGE_SHARE,
        "pageup" => top - page * PAGE_SHARE,
        "home" => px(0.0),
        "end" => end,
        _ => return None,
    };
    Some(target.min(end).max(px(0.0)))
}

/// Has `element` scroll down its content: with the wheel, and to what the keyboard reaches. An area
/// around it that scrolls too gets the wheel only once this one is at its end.
pub fn scrollable(element: Stateful<Div>, scroll: &ScrollHandle) -> Stateful<Div> {
    let area = ScrollArea::Handle(scroll.clone());
    let element = element
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(scroll);
    follows_focus(keeps_wheel(element, area.clone()), area, Axis::Vertical)
}

/// The same for a row that goes on sideways. A wheel that turns down is for the page.
pub fn scrollable_row(element: Stateful<Div>, scroll: &ScrollHandle) -> Stateful<Div> {
    let element = element
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(scroll);
    let area = ScrollArea::Handle(scroll.clone());
    follows_focus(element, area, Axis::Horizontal)
}

/// Keeps the wheel from the areas around `element`, which scrolls `area`, while `area` moves. GPUI
/// lets every area under the pointer scroll at once.
pub fn keeps_wheel<E: InteractiveElement + ParentElement>(element: E, area: ScrollArea) -> E {
    let before = Rc::new(Cell::new(px(0.0)));
    let note = {
        let (area, before) = (area.clone(), Rc::clone(&before));
        let listen = move |_, (), window: &mut Window, _: &mut App| {
            window.on_mouse_event(move |_: &ScrollEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    before.set(area.position().0);
                }
            });
        };
        canvas(|_, _, _| {}, listen)
    };
    element
        .child(note.absolute().size_0())
        .on_scroll(move |_, _, cx| {
            // Until the next frame it may be scrolled past its ends.
            let (now, most) = area.position();
            let inside = |top: Pixels| top.clamp(px(0.0), most);
            if inside(now) != inside(before.get()) {
                cx.stop_propagation();
            }
        })
}

/// Has the arrows, Page Up and Down, Home and End scroll `element`, as far as nothing inside it acts
/// on them.
pub fn scrolls_with_keys<E: InteractiveElement>(element: E, scroll: &ScrollHandle) -> E {
    let area = ScrollArea::Handle(scroll.clone());
    element.on_key_down(move |event: &KeyDownEvent, window, cx| {
        let is_typing = || window.context_stack().iter().any(|it| it.contains(EDITOR));
        if event.keystroke.modifiers.modified() || is_typing() {
            return;
        }
        let (top, end) = area.position();
        let page = area.viewport().size.height;
        let Some(target) = target(&event.keystroke.key, top, page, end) else {
            return;
        };
        if area.scroll_by(point(px(0.0), target - top)) != Point::default() {
            cx.stop_propagation();
            window.refresh();
        }
    })
}

/// The place of an area that scrolls by itself: what the page has left, which may be nothing. Its
/// content does not make the page any longer.
pub fn rest_of_page(region: impl Styled + IntoElement) -> Div {
    div()
        .relative()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .child(region.absolute().inset_0())
}

/// The part of a page that scrolls. Tab stops at it, so it can be read without a pointer.
pub fn scroll_region(
    id: &'static str,
    label: impl Into<SharedString>,
    scroll: &ScrollHandle,
    cx: &App,
) -> Stateful<Div> {
    let place = scroll.clone();
    let region = div()
        .id(id)
        .role(Role::Region)
        .aria_label(label)
        .tab_index(0)
        .on_action(move |_: &BringIntoView, _, cx| offer(place.bounds(), cx));
    let region = scrolls_with_keys(scrollable(region, scroll), scroll);
    outlined(region, colors(cx))
}

#[cfg(test)]
mod tests {
    use super::target;
    use gpui::px;

    #[test]
    fn keys_scroll_by_a_line_a_page_or_to_an_end() {
        let from = |key, top| target(key, px(top), px(400.0), px(1000.0)).map(f32::from);
        assert_eq!(from("down", 100.0), Some(140.0));
        assert_eq!(from("up", 100.0), Some(60.0));
        assert_eq!(from("pagedown", 100.0), Some(450.0));
        assert_eq!(from("pageup", 500.0), Some(150.0));
        assert_eq!(from("home", 500.0), Some(0.0));
        assert_eq!(from("end", 500.0), Some(1000.0));
        assert_eq!(from("a", 500.0), None);
    }

    #[test]
    fn scrolling_ends_at_both_ends() {
        let from = |key, top| target(key, px(top), px(400.0), px(1000.0)).map(f32::from);
        assert_eq!(from("up", 10.0), Some(0.0));
        assert_eq!(from("pagedown", 900.0), Some(1000.0));
    }
}
