use super::button::pressable;
use super::icon::icon;
use super::text::named;
use crate::theme::colors;
use gpui::{App, Div, Pixels, SharedString, Stateful, prelude::*, px};

const GROUP: &str = "icon-button";
const DISABLED_OPACITY: f32 = 0.5;

/// A drawing that can be pressed, without a frame, for something small beside a line of text.
pub struct IconButton {
    pub label: SharedString,
    pub drawing: &'static str,
    pub icon_size: f32,
    pub side: Pixels,
    pub disabled: bool,
}

impl IconButton {
    /// The caller adds what a press does.
    pub fn element(self, id: &'static str, cx: &App) -> Stateful<Div> {
        let colors = colors(cx);
        let drawing = icon(self.drawing, self.icon_size, colors.muted_foreground);
        let button = pressable(id, self.label.clone(), cx)
            .group(GROUP)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(self.side)
            .rounded(px(4.0));
        if self.disabled {
            return button
                .opacity(DISABLED_OPACITY)
                .tab_stop(false)
                .cursor_default()
                .child(named(&self.label).child(drawing));
        }
        let drawing = drawing.group_hover(GROUP, |style| style.text_color(colors.foreground));
        button
            .hover(|style| style.bg(colors.muted))
            .child(named(&self.label).child(drawing))
    }
}
