use super::candidates::{Candidates, Picks};
use super::config::{
    APEX_SHARE, FUNNEL_HEIGHT, NARROW_COLUMNS, SLOT_GAP, SLOT_LINE, SLOT_MAX_WIDTH, SLOT_NUMBER,
    SLOT_RATIO, SLOT_TEXT, slot_label, slot_number,
};
use crate::components::button::pressable;
use crate::components::item_thumb::{ItemThumb, ThumbSize};
use crate::components::text::{text, truncated};
use crate::theme::{Theme, TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    App, Bounds, Div, Hsla, PathBuilder, Pixels, Stateful, Window, canvas, div, point, prelude::*,
    px,
};
use oi_core::copy::common::EMPTY;
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::format_float;
use std::rc::Rc;

/// Takes the item with this id out.
pub type Remove = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// A place for each input, the filled ones first, and the lines that lead from them to the
/// outcomes.
pub fn slots(
    candidates: &Candidates,
    picks: &Picks,
    remove: &Remove,
    width: f32,
    window: &Window,
    cx: &App,
) -> Div {
    let count = candidates.input_count.max(1);
    let is_wide = Viewport::of(window).is_small_up();
    let columns = if is_wide { count } else { NARROW_COLUMNS };
    let width = width.min(as_length(count) * SLOT_MAX_WIDTH);
    let gaps = SLOT_GAP * as_length(columns - 1);
    let height = (width - gaps) / as_length(columns) * SLOT_RATIO;
    let places = (0..count).map(|index| {
        let place = match picks.items.get(index) {
            Some(item) => filled(index, item, height, remove, cx).into_any_element(),
            None => empty(index, height, cx).into_any_element(),
        };
        div().min_w(px(0.0)).child(place)
    });
    let colors = colors(cx);
    let filled = picks.items.len();
    let color = move |slot| {
        if slot < filled {
            colors.control
        } else {
            colors.border_strong
        }
    };
    let funnel = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            for slot in 0..count {
                paint_line(slot, count, color(slot), bounds, window);
            }
        },
    );
    div()
        .w(px(width))
        .child(
            div()
                .grid()
                .items_start()
                .grid_cols(u16::try_from(columns).unwrap_or(u16::MAX))
                .gap(px(SLOT_GAP))
                .children(places),
        )
        .child(funnel.w_full().h(FUNNEL_HEIGHT).mb(px(12.0)))
}

#[expect(clippy::cast_precision_loss, reason = "a trade-up has ten inputs")]
fn as_length(count: usize) -> f32 {
    count as f32
}

/// Where the line of a slot starts and ends, as parts of the width.
fn line(slot: usize, count: usize) -> (f32, f32) {
    let middle = (as_length(slot) + 0.5) / as_length(count);
    (middle, 0.5 + (middle - 0.5) * 2.0 * APEX_SHARE)
}

fn paint_line(slot: usize, count: usize, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let (foot, apex) = line(slot, count);
    let at = |across: f32, down: f32| {
        bounds.origin + point(bounds.size.width * across, bounds.size.height * down)
    };
    let mut path = PathBuilder::stroke(px(1.0));
    path.move_to(at(foot, 0.0));
    path.cubic_bezier_to(at(apex, 1.0), at(foot, 0.5), at(apex, 0.5));
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn number(index: usize, cx: &App) -> Div {
    text(slot_number(index))
        .absolute()
        .left(px(4.0))
        .top(px(4.0))
        .mono()
        .text_size(SLOT_NUMBER)
        .line_height(SLOT_LINE)
        .text_color(colors(cx).muted_foreground)
}

fn empty(index: usize, height: f32, cx: &App) -> Div {
    div()
        .relative()
        .w_full()
        .h(px(height))
        .rounded_sm()
        .border_1()
        .border_dashed()
        .border_color(colors(cx).control)
        .child(number(index, cx))
}

/// Grows past `height` when what is in it needs more, as on a phone.
fn filled(
    index: usize,
    item: &ListedItem,
    height: f32,
    remove: &Remove,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.global::<Theme>();
    let colors = theme.colors;
    let rarity = theme.thumb_colors(item.rarity_color.as_deref()).rarity;
    let rarity = rarity.map(|color| {
        let key = div().absolute().left(px(4.0)).right(px(4.0)).top(px(18.0));
        key.h(px(2.0)).bg(color)
    });
    let float = item.wear.map_or_else(|| EMPTY.to_owned(), format_float);
    let label = slot_label(&item.name, item.rarity_name.as_deref());
    let (remove, id) = (Rc::clone(remove), item.id.clone());
    // By place and not by item, so that the focus stays when several are taken out one by one.
    pressable(("slot", index), label.clone(), cx)
        .debug_selector(|| format!("text:{label}"))
        .relative()
        .w_full()
        .min_h(px(height))
        .flex()
        .flex_col()
        .justify_end()
        .rounded_sm()
        .border_1()
        .border_color(colors.control)
        .bg(colors.card)
        .p(px(4.0))
        .text_size(SLOT_TEXT)
        .line_height(SLOT_LINE)
        .hover(|style| style.bg(colors.muted))
        .child(number(index, cx))
        .children(rarity)
        .child(div().mt(px(20.0)).mb_auto().self_center().child(ItemThumb {
            url: item.image_url.clone().map(Into::into),
            rarity: item.rarity_color.clone().map(Into::into),
            size: ThumbSize::Slot,
        }))
        .child(text(float).mono().tabular())
        .child(truncated(item.name.clone()).text_color(colors.muted_foreground))
        .on_click(move |_, window, cx| remove(&id, window, cx))
}

#[cfg(test)]
mod tests {
    use super::line;

    #[test]
    fn the_lines_meet_around_the_middle() {
        let near = |(foot, apex): (f32, f32), expected: (f32, f32)| {
            assert!((foot - expected.0).abs() < 1e-6, "{foot}");
            assert!((apex - expected.1).abs() < 1e-6, "{apex}");
        };
        near(line(0, 10), (0.05, 0.464));
        near(line(9, 10), (0.95, 0.536));
        near(line(2, 5), (0.5, 0.5));
    }
}
