use super::dialog::{DialogLayer, Direction};
use crate::keys::{Dismiss, FocusNext, FocusPrevious};
use crate::theme::{TypeScale, colors, fonts};
use gpui::{App, Div, Entity, IntoElement, Stateful, Window, div, prelude::*};

/// What everything in the window is drawn in: the colours and the font, the dialogs above the
/// page, and the keys that no smaller part acts on.
pub fn window_root(
    content: impl IntoElement,
    dialogs: &Entity<DialogLayer>,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    let (next, previous, dismiss) = (dialogs.clone(), dialogs.clone(), dialogs.clone());
    let go = |dialogs: &Entity<DialogLayer>, direction, window: &mut Window, cx: &mut App| {
        dialogs.update(cx, |dialogs, cx| dialogs.move_focus(direction, window, cx))
    };
    div()
        .id("openinventory")
        .track_focus(dialogs.read(cx).base_focus())
        .relative()
        .size_full()
        .bg(colors.background)
        .text_color(colors.foreground)
        .font_family(fonts::SANS)
        .type_body()
        .on_action(move |_: &FocusNext, window, cx| {
            if !go(&next, Direction::Forwards, window, cx) {
                window.focus_next(cx);
            }
        })
        .on_action(move |_: &FocusPrevious, window, cx| {
            if !go(&previous, Direction::Backwards, window, cx) {
                window.focus_prev(cx);
            }
        })
        .on_action(move |_: &Dismiss, window, cx| {
            if !dismiss.update(cx, |dialogs, cx| dialogs.dismiss(window, cx)) {
                cx.propagate();
            }
        })
        .child(content)
        .child(dialogs.clone())
}
