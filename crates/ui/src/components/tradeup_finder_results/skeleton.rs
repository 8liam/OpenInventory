use crate::components::skeleton::{Skeleton, loading_region};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{App, Div, Stateful, Window, div, prelude::*, px};

const CARDS: usize = 3;
const OUTCOMES: usize = 3;

/// Placeholders while the search runs. How many contracts it finds varies.
pub fn finder_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Stateful<Div> {
    let viewport = Viewport::of(window);
    let columns = match (viewport.is_large_up(), viewport.is_small_up()) {
        (true, _) => 3,
        (false, true) => 2,
        (false, false) => 1,
    };
    let line = |width: f32, height: f32| {
        let line = skeleton.block(px(width), px(height));
        line.max_w_full().mb(px(8.0))
    };
    let cards = (0..CARDS).map(|_| {
        let outcomes = (0..OUTCOMES).map(|_| skeleton.block(px(0.0), px(24.0)).w_full());
        let outcomes = div()
            .grid()
            .grid_cols(columns)
            .gap(px(4.0))
            .children(outcomes);
        div()
            .rounded_lg()
            .border_1()
            .border_color(colors(cx).border)
            .p(px(12.0))
            .child(line(288.0, 16.0))
            .child(line(384.0, 12.0))
            .child(outcomes)
    });
    loading_region(div().flex().flex_col().gap(px(12.0)).children(cards))
}
