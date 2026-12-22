use super::button::focus_ring;
use super::icon::icon;
use crate::assets::icons;
use crate::theme::{BoxColors, Theme, colors};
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
            None => painted(element, cx.global::<Theme>().unticked_box()),
        })
        .on_click(move |_, window, cx| {
            // A row that holds the box may have a click of its own.
            cx.stop_propagation();
            on_toggle(&next, window, cx);
        });
    focus_ring(element, colors)
}

/// The look of an unticked box that cannot be ticked.
pub fn disabled(tick_box: Stateful<Div>, cx: &App) -> Stateful<Div> {
    painted(tick_box, cx.global::<Theme>().disabled_box()).cursor_not_allowed()
}

fn painted(tick_box: Stateful<Div>, colors: BoxColors) -> Stateful<Div> {
    tick_box.border_color(colors.border).bg(colors.fill)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Fill, Hsla, TestAppContext, rgb};
    use oi_core::theme::{PaletteId, ResolvedScheme};

    /// The colours are the ones in React's pictures.
    #[gpui::test]
    fn an_unticked_box_has_the_greys_of_the_browser_in_every_palette(cx: &mut TestAppContext) {
        for palette in PaletteId::ALL {
            for (scheme, fill, border, disabled_fill) in [
                (ResolvedScheme::Light, 0xff_ff_ff, 0x76_76_76, 0xf8_f8_f8),
                (ResolvedScheme::Dark, 0x3b_3b_3b, 0x85_85_85, 0x39_39_39),
            ] {
                cx.update(|cx| {
                    cx.set_global(Theme::new(palette, scheme));
                    let mut tick_box = checkbox("box", Checked::No, "Box", |_, _, _| {}, cx);
                    let style = tick_box.style();
                    let color = |hex| Hsla::from(rgb(hex));
                    assert_eq!(style.background, Some(Fill::from(color(fill))));
                    assert_eq!(style.border_color, Some(color(border)));
                    let mut tick_box = disabled(tick_box, cx);
                    let fill = tick_box.style().background.clone();
                    assert_eq!(fill, Some(Fill::from(color(disabled_fill))));
                });
            }
        }
    }
}
