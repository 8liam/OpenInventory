use super::button::focus_ring;
use crate::theme::colors;
use gpui::{
    App, KeyDownEvent, Pixels, Role, ScrollHandle, SharedString, Stateful, div, point, prelude::*,
    px,
};

/// How far an arrow key scrolls.
const LINE: Pixels = px(40.0);
/// How much of the visible part Page Down moves on by.
const PAGE_SHARE: f32 = 0.875;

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

/// The part of a page that scrolls. Tab stops at it, and the arrows, Page Up and Down, Home and End
/// scroll it, so it can be read without a pointer.
pub fn scroll_region(
    id: &'static str,
    label: impl Into<SharedString>,
    scroll: &ScrollHandle,
    cx: &App,
) -> Stateful<gpui::Div> {
    let handle = scroll.clone();
    let region = div()
        .id(id)
        .role(Role::Region)
        .aria_label(label)
        .tab_index(0)
        .flex_1()
        .min_h(px(0.0))
        .overflow_y_scroll()
        .track_scroll(scroll)
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            let offset = handle.offset();
            let end = handle.max_offset().y;
            let page = handle.bounds().size.height;
            let Some(top) = target(&event.keystroke.key, -offset.y, page, end) else {
                return;
            };
            handle.set_offset(point(offset.x, -top));
            cx.stop_propagation();
            window.refresh();
        });
    focus_ring(region, colors(cx))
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
