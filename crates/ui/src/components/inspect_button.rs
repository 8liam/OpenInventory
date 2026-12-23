use super::button::focus_ring;
use super::icon::icon;
use super::item_action::{ItemAction, ItemContext};
use crate::assets::icons;
use crate::theme::colors;
use gpui::{App, Div, Role, Stateful, div, prelude::*, px};
use oi_core::items::inspect::can_inspect;
use oi_core::items::listed_item::ListedItem;
use std::rc::Rc;
use std::sync::Arc;

pub const INSPECT: &str = "Inspect";
const SIDE: f32 = 24.0;
const ICON_SIZE: f32 = 14.0;

/// Opens the item's inspect card. `None` for an item that has nothing to inspect.
pub fn inspect_button(
    item: &Arc<ListedItem>,
    context: &ItemContext,
    cx: &App,
) -> Option<Stateful<Div>> {
    const GROUP: &str = "inspect";
    if !can_inspect(item) {
        return None;
    }
    let colors = colors(cx);
    let (act, asked) = (Rc::clone(&context.act), Arc::clone(item));
    let button = div()
        .id(GROUP)
        .group(GROUP)
        .debug_selector(|| format!("text:{INSPECT}: {}", item.name))
        .role(Role::Button)
        .aria_label(format!("{INSPECT}: {}", item.name))
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(SIDE))
        .rounded_md()
        .border_1()
        .border_color(colors.control)
        .bg(colors.background)
        .hover(|style| style.border_color(colors.accent_ink))
        .child(
            icon(icons::SCAN, ICON_SIZE, colors.muted_foreground)
                .group_hover(GROUP, |style| style.text_color(colors.accent_ink)),
        )
        .on_click(move |_, window, cx| {
            // The row or card it is on has a click of its own.
            cx.stop_propagation();
            act(ItemAction::Inspect(Arc::clone(&asked)), window, cx);
        });
    Some(focus_ring(button, colors))
}
