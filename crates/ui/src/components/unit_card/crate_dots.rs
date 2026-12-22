use super::config::{COLUMNS, DOT_RADIUS, slots};
use crate::theme::Theme;
use gpui::{
    App, Bounds, Div, Hsla, Pixels, Role, Stateful, Window, canvas, div, fill, point, prelude::*,
    px, size,
};
use oi_core::storage::config::storage_limits::UNIT_CAPACITY;

const ROWS: u32 = UNIT_CAPACITY / COLUMNS;

/// Every place in a unit as a dot, filled in order.
#[expect(clippy::cast_precision_loss, reason = "50 by 20")]
pub fn crate_dots(item_count: u32, width: Pixels, cx: &App) -> Stateful<Div> {
    let theme = cx.global::<Theme>();
    let (stored, empty) = (theme.wear_fills()[1], theme.slot_empty());
    let used = item_count.min(UNIT_CAPACITY);
    let cell = width / COLUMNS as f32;
    let dots = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint(bounds, used, (stored, empty), cell, window),
    );
    div()
        .id("dots")
        .role(Role::Image)
        .aria_label(slots(used, UNIT_CAPACITY))
        .flex_none()
        .w(width)
        .h(cell * ROWS as f32)
        .child(dots.size_full())
}

#[expect(clippy::cast_precision_loss, reason = "50 by 20")]
fn paint(
    bounds: Bounds<Pixels>,
    used: u32,
    (stored, empty): (Hsla, Hsla),
    cell: Pixels,
    window: &mut Window,
) {
    // A thousand dots of a card that is scrolled away are not worth drawing.
    if !window.content_mask().bounds.intersects(&bounds) {
        return;
    }
    let side = cell * DOT_RADIUS * 2.0;
    let inset = (cell - side) / 2.0;
    for slot in 0..UNIT_CAPACITY {
        let (row, column) = ((slot / COLUMNS) as f32, (slot % COLUMNS) as f32);
        let dot = Bounds {
            origin: bounds.origin + point(cell * column + inset, cell * row + inset),
            size: size(side, side),
        };
        let color = if slot < used { stored } else { empty };
        window.paint_quad(fill(dot, color).corner_radii(side.max(px(0.0)) / 2.0));
    }
}
