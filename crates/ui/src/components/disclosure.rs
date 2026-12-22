use super::button::focus_ring;
use super::icon::icon;
use super::text::text;
use crate::assets::icons;
use crate::theme::colors;
use gpui::{App, ClickEvent, Div, FontWeight, Hsla, Role, Window, div, prelude::*, px};

const TRIANGLE_SIZE: f32 = 8.0;

/// How the words of a disclosure look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisclosureLook {
    /// Something extra below a chart.
    Quiet,
    /// Something to read.
    Plain,
}

/// The line that shows and hides what is below it. The caller keeps whether it is open.
pub fn disclosure(
    id: &'static str,
    words: &'static str,
    is_open: bool,
    look: DisclosureLook,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let colors = colors(cx);
    let (triangle, ink): (_, Hsla) = match (is_open, look) {
        (false, DisclosureLook::Quiet) => (icons::CLOSED, colors.muted_foreground),
        (true, DisclosureLook::Quiet) => (icons::OPEN, colors.muted_foreground),
        (false, DisclosureLook::Plain) => (icons::CLOSED, colors.foreground),
        (true, DisclosureLook::Plain) => (icons::OPEN, colors.foreground),
    };
    let summary = div()
        .id(id)
        .role(Role::Button)
        .aria_label(words)
        .aria_expanded(is_open)
        .tab_index(0)
        .flex()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .rounded_sm()
        .text_color(ink)
        .map(|summary| match look {
            DisclosureLook::Quiet => {
                summary.hover(|style| style.text_color(colors.foreground).underline())
            }
            DisclosureLook::Plain => summary.font_weight(FontWeight::MEDIUM),
        })
        .child(icon(triangle, TRIANGLE_SIZE, ink))
        .child(text(words))
        .on_click(on_toggle);
    div().flex().child(focus_ring(summary, colors))
}
