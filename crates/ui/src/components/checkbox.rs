use super::button::focus_ring;
use super::icon::icon;
use crate::assets::icons;
use crate::theme::colors;
use gpui::{
    App, Div, ElementId, Role, SharedString, Stateful, Toggled, Window, div, prelude::*, px,
};

const SIDE: f32 = 16.0;
const MARK_SIZE: f32 = 12.0;
const RADIUS: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    Yes,
    No,
    /// Of the things the box stands for, some are ticked and some are not.
    Some,
}

impl From<bool> for Checked {
    fn from(checked: bool) -> Self {
        if checked { Self::Yes } else { Self::No }
    }
}

/// The box alone, 16px wide. `label` is its name for screen readers. `on_toggle` gets what the box
/// should become; a half-checked one becomes ticked.
pub fn checkbox(
    id: impl Into<ElementId>,
    state: Checked,
    label: impl Into<SharedString>,
    on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    let (toggled, mark) = match state {
        Checked::Yes => (Toggled::True, Some(icons::CHECK_BOLD)),
        Checked::No => (Toggled::False, None),
        Checked::Some => (Toggled::Mixed, Some(icons::MINUS_BOLD)),
    };
    let next = state != Checked::Yes;
    let element = div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(label)
        .aria_toggled(toggled)
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(SIDE))
        .rounded(px(RADIUS))
        .border_1()
        .map(|element| match mark {
            Some(mark) => element
                .border_color(colors.accent_ink)
                .bg(colors.accent_ink)
                .child(icon(mark, MARK_SIZE, colors.background)),
            None => element.border_color(colors.control).bg(colors.background),
        })
        .on_click(move |_, window, cx| {
            // A row that holds the box may have a click of its own.
            cx.stop_propagation();
            on_toggle(&next, window, cx);
        });
    focus_ring(element, colors)
}
