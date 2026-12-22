use super::radio_group::{RadioGroup, checked};
use super::text::text;
use crate::theme::{Theme, colors};
use gpui::{App, BoxShadow, Div, Hsla, Pixels, Role, Stateful, Window, div, point, prelude::*, px};
use oi_core::copy::tradeup::{RARITY, rarity_name};
use oi_core::tradeup::config::RARITIES;

const ID: &str = "rarity";
const SIDE: Pixels = px(22.0);
const INACTIVE_OPACITY: f32 = 0.55;
const RING_WIDTH: Pixels = px(2.0);
const BUBBLE_SIZE: Pixels = px(11.0);
const BUBBLE_LINE: Pixels = px(16.0);
/// How far above the middle of the picker's row the bubble ends: 130% of a circle.
const BUBBLE_BOTTOM: Pixels = px(28.6);
/// The bubble is centred in a box this wide, because GPUI cannot shift it by half its own width.
const BUBBLE_ROOM: Pixels = px(122.0);

fn name(index: usize) -> &'static str {
    rarity_name(RARITIES[index].id).unwrap_or_default()
}

/// The circle's own colour around it, after a gap.
fn chosen_ring(color: Hsla, gap: Hsla) -> Vec<BoxShadow> {
    let ring = |color, spread_radius| BoxShadow {
        color,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius,
        inset: false,
    };
    vec![ring(color, RING_WIDTH * 2.0), ring(gap, RING_WIDTH)]
}

fn bubble(name: &'static str, cx: &App) -> Div {
    let colors = colors(cx);
    div()
        .absolute()
        .bottom(BUBBLE_BOTTOM)
        .left((SIDE - BUBBLE_ROOM) / 2.0)
        .w(BUBBLE_ROOM)
        .flex()
        .justify_center()
        .child(
            div()
                .rounded_md()
                .border_1()
                .border_color(colors.border_strong)
                .bg(colors.card)
                .px(px(8.0))
                .py(px(4.0))
                .text_size(BUBBLE_SIZE)
                .line_height(BUBBLE_LINE)
                .text_color(colors.foreground)
                .whitespace_nowrap()
                .child(text(name)),
        )
}

/// A row of circles in the colours of the rarities, of which one is chosen. Its name stands beside
/// them, so the colour is never the only cue. Choosing the chosen one again tells `on_choose` too.
pub fn rarity_picker(
    chosen: &str,
    on_choose: impl Fn(&'static str, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let colors = colors(cx);
    let chosen = RARITIES.iter().position(|rarity| rarity.id == chosen);
    let chosen = chosen.unwrap_or(0);
    let choose = move |index: usize, window: &mut Window, cx: &mut App| {
        on_choose(RARITIES[index].id, window, cx);
    };
    let group = RadioGroup::new(ID, RARITIES.len(), Some(chosen), choose, window, cx);
    // Which circle the pointer is on.
    let pointed = window.use_keyed_state("rarity-pointed", cx, |_, _| None::<usize>);
    let circles: Vec<_> = (0..RARITIES.len())
        .map(|index| {
            let is_pointed = *pointed.read(cx) == Some(index);
            let names_itself = is_pointed || group.has_keyboard(index, window);
            let pointed = pointed.clone();
            let point_at = move |inside: &bool, _: &mut Window, cx: &mut App| {
                let inside = *inside;
                pointed.update(cx, |pointed, cx| {
                    if inside {
                        *pointed = Some(index);
                    } else if *pointed == Some(index) {
                        *pointed = None;
                    }
                    cx.notify();
                });
            };
            let circle = circle(index, index == chosen, names_itself, cx).on_hover(point_at);
            // The bubble is beside the circle and not in it, so that it does not fade with it.
            div()
                .relative()
                .flex_none()
                .child(group.choice(circle, index, cx))
                .children(names_itself.then(|| bubble(name(index), cx)))
        })
        .collect();
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_color(colors.muted_foreground)
        .child(text(RARITY))
        .child(
            div()
                .id(ID)
                .role(Role::RadioGroup)
                .aria_label(RARITY)
                .flex()
                .items_center()
                .gap(px(8.0))
                .children(circles),
        )
        .child(text(name(chosen)).text_color(colors.foreground))
}

fn circle(index: usize, is_chosen: bool, is_lit: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.global::<Theme>();
    let color = theme.chart_color(Some(RARITIES[index].color));
    let name = name(index);
    div()
        .id(name)
        .debug_selector(|| format!("text:{name}"))
        .role(Role::RadioButton)
        .aria_label(name)
        .aria_toggled(checked(is_chosen))
        .size(SIDE)
        .rounded_full()
        .bg(color)
        .when(!is_chosen && !is_lit, |circle| {
            circle.opacity(INACTIVE_OPACITY)
        })
        .when(is_chosen, |circle| {
            circle.shadow(chosen_ring(color, theme.colors.background))
        })
}
