use super::config::{BreakdownKey, DEFAULT_TAB, ROW_LIMIT};
use super::slices::color_slices;
use crate::components::bar_list::{bar_list, bar_list_skeleton, bar_rows};
use crate::components::button::focus_ring;
use crate::components::donut_chart::{donut_chart, donut_skeleton, slice_at};
use crate::components::panel::{card, panel_title};
use crate::components::skeleton::Skeleton;
use crate::components::text::text;
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Bounds, Context, Div, FontWeight, IntoElement, MouseMoveEvent, Pixels, Point, Render,
    Role, Stateful, Window, div, prelude::*, px,
};
use oi_core::copy::dashboard::{BREAKDOWN_TITLE, OTHER_LABEL};
use oi_core::items::dashboard_types::{Dashboard, Slice};
use std::cell::Cell;
use std::rc::Rc;

/// Between the ring, or without one the tabs, and the list.
const LIST_GAP: Pixels = px(20.0);
/// Below the tabs.
const HEADER_GAP: Pixels = px(16.0);

/// One panel, one question at a time: where the value sits by type, rarity, wear or location.
pub struct BreakdownPanel {
    dashboard: Rc<Dashboard>,
    currency: &'static str,
    selected: BreakdownKey,
    /// The label of the slice the pointer is on, in the ring or in the list.
    highlight: Option<String>,
    /// Where the ring was last drawn.
    ring: Rc<Cell<Bounds<Pixels>>>,
}

impl BreakdownPanel {
    pub fn new(dashboard: Rc<Dashboard>, currency: &'static str) -> Self {
        Self {
            dashboard,
            currency,
            selected: DEFAULT_TAB,
            highlight: None,
            ring: Rc::default(),
        }
    }

    pub fn show(
        &mut self,
        dashboard: Rc<Dashboard>,
        currency: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.dashboard = dashboard;
        self.currency = currency;
        cx.notify();
    }

    fn slices(&self) -> Vec<Slice> {
        let slices = self.selected.slices(&self.dashboard);
        color_slices(&slices, OTHER_LABEL, self.selected.scheme())
    }

    fn set_highlight(&mut self, highlight: Option<String>, cx: &mut Context<Self>) {
        if self.highlight != highlight {
            self.highlight = highlight;
            cx.notify();
        }
    }

    fn point_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let mut slices = self.slices();
        let found = slice_at(&slices, position - self.ring.get().origin);
        self.set_highlight(found.map(|index| slices.swap_remove(index).label), cx);
    }

    fn tabs(&self, cx: &mut Context<Self>) -> Div {
        let tabs = BreakdownKey::ALL.map(|key| {
            let choose = cx.listener(move |this, _, _, cx| {
                this.selected = key;
                this.highlight = None;
                cx.notify();
            });
            let tab = tab(key, self.selected == key, cx)
                .tab_index(0)
                .cursor_pointer();
            focus_ring(tab, colors(cx)).on_click(choose)
        });
        tab_list(cx).children(tabs)
    }

    fn ring(&self, slices: &[Slice], cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let total: f64 = slices.iter().map(|slice| slice.value).sum();
        if total <= 0.0 {
            return None;
        }
        let highlight = self.highlight.as_deref();
        let ring = donut_chart(slices, highlight, self.currency, Rc::clone(&self.ring), cx);
        let ring = ring
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                this.point_at(event.position, cx);
            }))
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                this.point_at(event.position(), cx);
            }))
            .on_hover(cx.listener(|this, inside: &bool, _, cx| {
                if !inside {
                    this.set_highlight(None, cx);
                }
            }));
        Some(ring)
    }
}

fn frame(tabs: Div, cx: &App) -> Div {
    card(cx).p(px(16.0)).child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .mb(HEADER_GAP)
            .child(panel_title(BREAKDOWN_TITLE))
            .child(tabs),
    )
}

fn tab_list(cx: &App) -> Div {
    div()
        .flex()
        .gap(px(2.0))
        .rounded_md()
        .border_1()
        .border_color(colors(cx).control)
        .p(px(2.0))
}

fn tab(key: BreakdownKey, active: bool, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let tab = div()
        .id(key.label())
        .role(Role::Tab)
        .aria_label(key.label())
        .aria_selected(active)
        .flex()
        .items_center()
        .h(px(24.0))
        .rounded_sm()
        .border_1()
        .px(px(8.0))
        .type_xs()
        .child(text(key.label()));
    if active {
        tab.border_color(colors.accent_edge)
            .bg(colors.accent)
            .text_color(colors.accent_foreground)
            .font_weight(FontWeight::SEMIBOLD)
    } else {
        tab.border_color(gpui::transparent_black())
            .text_color(colors.muted_foreground)
            .hover(|style| style.bg(colors.muted).text_color(colors.foreground))
    }
}

impl Render for BreakdownPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let slices = self.slices();
        let rows = bar_rows(&slices, self.highlight.as_deref(), self.currency, cx);
        let rows = rows.into_iter().zip(&slices).map(|(row, slice)| {
            let label = slice.label.clone();
            row.on_hover(cx.listener(move |this, inside: &bool, _, cx| {
                this.set_highlight(inside.then(|| label.clone()), cx);
            }))
        });
        let rows: Vec<_> = rows.collect();
        let ring = self.ring(&slices, cx);
        // In a browser the two margins around a missing ring overlap; GPUI adds them up.
        let list_gap = if ring.is_some() {
            LIST_GAP
        } else {
            LIST_GAP - HEADER_GAP
        };
        frame(self.tabs(cx), cx)
            .children(ring.map(|ring| div().flex().justify_center().child(ring)))
            .child(bar_list(cx).mt(list_gap).children(rows))
    }
}

/// The real title and tabs (they need no data), with a ring and rows where the numbers go.
pub fn breakdown_skeleton(skeleton: Skeleton, cx: &App) -> Div {
    let tabs = BreakdownKey::ALL.map(|key| tab(key, key == DEFAULT_TAB, cx));
    // The tail folds into one "Other" row, hence one more than the row limit.
    let rows = bar_list_skeleton(ROW_LIMIT + 1, skeleton, cx);
    frame(tab_list(cx).children(tabs), cx)
        .child(
            div()
                .flex()
                .justify_center()
                .child(donut_skeleton(skeleton)),
        )
        .child(rows.mt(LIST_GAP))
}
