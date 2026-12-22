//! Buttons and toggle chips. The caller adds the click handler and what is inside.

use crate::assets::icons;
use crate::components::bring_into_view::shown_on_focus;
use crate::components::icon::icon;
use crate::theme::{Colors, TypeScale, colors};
use gpui::{
    App, BoxShadow, Div, ElementId, FontWeight, Hsla, InteractiveElement, Pixels, Role,
    SharedString, Stateful, Toggled, point, prelude::*, px,
};

pub(super) const DISABLED_OPACITY: f32 = 0.45;
/// How much of the red the outline has, and the fill under the pointer.
const OUTLINE_SHARE: f32 = 0.7;
const OUTLINE_HOVER_SHARE: f32 = 0.1;
const RING_WIDTH: Pixels = px(2.0);
const CHECK_SIZE: f32 = 11.0;

/// What the keyboard can be on: it comes into view then, and has an outline of 2px, 2px away from it.
pub fn focus_ring<E: InteractiveElement + ParentElement>(element: E, colors: Colors) -> E {
    outlined(shown_on_focus(element), colors)
}

/// Only the outline, for an element that says itself where it is.
pub(super) fn outlined<E: InteractiveElement>(element: E, colors: Colors) -> E {
    element.focus_visible(|style| style.shadow(ring_shadow(colors)))
}

/// That outline by itself, for an element that decides on its own when to show it.
pub(super) fn ring_shadow(colors: Colors) -> Vec<BoxShadow> {
    let ring = |color: Hsla, spread| BoxShadow {
        color,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: spread,
        inset: false,
    };
    vec![
        ring(colors.accent_ink, RING_WIDTH * 2.0),
        ring(colors.background, RING_WIDTH),
    ]
}

/// What every button has: a name for screen readers, and a place in the tab order while enabled.
pub fn pressable(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    let element = gpui::div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .cursor_pointer();
    focus_ring(element, colors(cx))
}

/// A button with a frame, which the sizes start from. `hover` is its fill under the pointer.
fn framed(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    disabled: bool,
    hover: Hsla,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    pressable(id, label, cx)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .rounded_md()
        .border_1()
        .border_color(colors.control)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .map(|button| dim_or_hover(button, disabled, hover))
}

/// A bordered button of the regular size, `h-8`.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    disabled: bool,
    cx: &App,
) -> Stateful<Div> {
    framed(id, label, disabled, colors(cx).muted, cx)
        .h(px(32.0))
        .px(px(12.0))
}

/// A bordered button of the regular size that is switched on: `fill` stays under the pointer too.
pub fn pressed_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    fill: Hsla,
    cx: &App,
) -> Stateful<Div> {
    framed(id, label, false, fill, cx)
        .h(px(32.0))
        .px(px(12.0))
        .bg(fill)
}

/// A bordered button of the small size, `h-7`.
pub fn small_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    disabled: bool,
    cx: &App,
) -> Stateful<Div> {
    framed(id, label, disabled, colors(cx).muted, cx)
        .h(px(28.0))
        .px(px(8.0))
        .type_xs()
}

/// The one filled button of a view.
pub fn primary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    disabled: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    pressable(id, label, cx)
        .flex()
        .items_center()
        .justify_center()
        .h(px(32.0))
        .gap(px(6.0))
        .px(px(12.0))
        .rounded_md()
        .border_1()
        .border_color(colors.primary_edge)
        .bg(colors.primary)
        .text_color(colors.primary_foreground)
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .map(|button| dim_or_hover(button, disabled, colors.primary_hover))
}

/// The filled button that does what cannot be undone. While `disabled` it cannot be reached.
pub fn destructive_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    disabled: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    framed(id, label, disabled, colors.destructive_solid_hover, cx)
        .h(px(32.0))
        .px(px(12.0))
        .border_color(gpui::transparent_black())
        .bg(colors.destructive_solid)
        .text_color(gpui::white())
}

/// A red outline, for a list where a filled red button in each row would shout.
fn destructive_outline(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    let red = colors(cx).destructive;
    framed(id, label, false, red.opacity(OUTLINE_HOVER_SHARE), cx)
        .border_color(red.opacity(OUTLINE_SHARE))
        .text_color(red)
}

/// Leads to something that cannot be undone, and asks first. Of the regular size.
pub fn destructive_outline_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    destructive_outline(id, label, cx).h(px(32.0)).px(px(12.0))
}

/// The same in the small size.
pub fn small_destructive_outline_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    destructive_outline(id, label, cx)
        .h(px(28.0))
        .px(px(8.0))
        .type_xs()
}

/// A button without a frame, for the way out beside the button that matters. The caller gives it
/// its size.
pub fn ghost_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    pressable(id, label, cx)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(gpui::transparent_black())
        .text_color(colors.muted_foreground)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .hover(|style| style.bg(colors.muted).text_color(colors.foreground))
}

/// A toggle chip with its label.
pub fn pill(
    id: impl Into<ElementId>,
    label: &'static str,
    active: bool,
    disabled: bool,
    cx: &App,
) -> Stateful<Div> {
    pill_frame(id, label, active, disabled, cx).child(super::text::text(label))
}

/// A toggle chip: filled with a tick when active, an outline otherwise. The tick keeps the state
/// readable without colour. The words after it are the caller's.
pub fn pill_frame(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    disabled: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    pressable(id, label, cx)
        .aria_toggled(if active {
            Toggled::True
        } else {
            Toggled::False
        })
        .flex()
        .flex_none()
        .items_center()
        .h(px(28.0))
        .gap(px(6.0))
        .px(px(10.0))
        .rounded_md()
        .border_1()
        .type_xs()
        .whitespace_nowrap()
        .map(|pill| {
            if active {
                pill.border_color(colors.accent_edge)
                    .bg(colors.accent)
                    .text_color(colors.accent_foreground)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(icon(
                        icons::CHECK_BOLD,
                        CHECK_SIZE,
                        colors.accent_foreground,
                    ))
                    .when(disabled, |pill| pill.opacity(DISABLED_OPACITY))
            } else {
                let pill = pill.border_color(colors.control);
                dim_or_hover(pill, disabled, colors.muted)
            }
        })
}

fn dim_or_hover(button: Stateful<Div>, disabled: bool, hover: Hsla) -> Stateful<Div> {
    if disabled {
        button
            .opacity(DISABLED_OPACITY)
            .tab_stop(false)
            .cursor_default()
    } else {
        button.hover(|style| style.bg(hover))
    }
}
