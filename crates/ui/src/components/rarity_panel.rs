use super::bar_list::{bar_list, bar_list_skeleton, bar_rows};
use super::donut_chart::{Readout, donut_chart, donut_skeleton, slice_at};
use super::figures::Figures;
use super::panel::panel;
use super::skeleton::Skeleton;
use crate::theme::safe_data_color;
use gpui::{
    App, Bounds, Context, Div, IntoElement, MouseMoveEvent, Pixels, Point, Render, Window, div,
    prelude::*, px,
};
use oi_core::cases::config::UNKNOWN_RARITY_COLOR;
use oi_core::cases::config::skeleton::RARITY_ROWS;
use oi_core::cases::rarity_slices::build_rarity_slices;
use oi_core::cases::types::CaseStats;
use oi_core::copy::cases::{RARITY_TITLE, UNKNOWN_RARITY, kind_copy};
use oi_core::items::dashboard_types::Slice;
use std::cell::Cell;
use std::rc::Rc;

const LIST_GAP: Pixels = px(20.0);
/// The list ends there. The ring has every slice.
const ROW_LIMIT: usize = 8;

/// How the pulls of a kind split by rarity.
pub struct RarityPanel {
    slices: Vec<Slice>,
    total_label: &'static str,
    /// The label of the slice the pointer is on.
    highlight: Option<String>,
    /// Where the ring was last drawn.
    ring: Rc<Cell<Bounds<Pixels>>>,
}

fn slices(stats: &CaseStats) -> Vec<Slice> {
    let slices = build_rarity_slices(
        &stats.rarity,
        stats.total,
        UNKNOWN_RARITY,
        UNKNOWN_RARITY_COLOR,
    );
    let slices = slices.into_iter().map(|slice| Slice {
        label: slice.label,
        value: slice.value.into(),
        count: slice.count,
        color: Some(safe_data_color(&slice.color)),
    });
    slices.collect()
}

fn frame(ring: impl IntoElement, list: Div, cx: &App) -> Div {
    let body = div()
        .child(div().flex().justify_center().child(ring))
        .child(list.mt(LIST_GAP));
    // As high as what is beside it.
    panel(RARITY_TITLE, body, cx).flex_grow(1.0)
}

impl RarityPanel {
    pub fn new(stats: &CaseStats) -> Self {
        Self {
            slices: slices(stats),
            total_label: kind_copy(stats.kind).headline,
            highlight: None,
            ring: Rc::default(),
        }
    }

    pub fn show(&mut self, stats: &CaseStats, cx: &mut Context<Self>) {
        self.slices = slices(stats);
        self.total_label = kind_copy(stats.kind).headline;
        cx.notify();
    }

    fn set_highlight(&mut self, highlight: Option<String>, cx: &mut Context<Self>) {
        if self.highlight != highlight {
            self.highlight = highlight;
            cx.notify();
        }
    }

    fn point_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let index = slice_at(&self.slices, position - self.ring.get().origin);
        let slice = index.and_then(|index| self.slices.get(index));
        self.set_highlight(slice.map(|slice| slice.label.clone()), cx);
    }
}

impl Render for RarityPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let readout = Readout {
            total_label: self.total_label,
            figures: Figures::Count,
        };
        let highlight = self.highlight.as_deref();
        let ring = donut_chart(&self.slices, highlight, readout, Rc::clone(&self.ring), cx)
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                this.point_at(event.position, cx);
            }))
            .on_hover(cx.listener(|this, inside: &bool, _, cx| {
                if !inside {
                    this.set_highlight(None, cx);
                }
            }));
        let rows = bar_rows(&self.slices, None, Figures::Count, cx);
        let list = bar_list(cx).children(rows.into_iter().take(ROW_LIMIT));
        frame(ring, list, cx)
    }
}

pub fn rarity_panel_skeleton(skeleton: Skeleton, cx: &App) -> Div {
    let list = bar_list_skeleton(RARITY_ROWS, skeleton, cx);
    frame(donut_skeleton(skeleton), list, cx)
}
