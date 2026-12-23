use super::case_rarity_insights::insights_frame;
use super::case_summary::case_summary_skeleton;
use super::kind_pills::kind_pills_skeleton;
use super::monthly_bars;
use super::opening_list::{opening_list_skeleton, pulled_list_skeleton};
use super::panel::{card, panel};
use super::rarity_panel::rarity_panel_skeleton;
use super::scroll_region::rest_of_page;
use super::skeleton::Skeleton;
use crate::viewport::Viewport;
use gpui::{App, Div, IntoElement, Role, Stateful, Window, div, prelude::*, px, relative};
use oi_core::cases::config::DEFAULT_OPENING_KIND;
use oi_core::cases::config::skeleton::{RAREST_ROWS, RECENT_ROWS, SOURCE_ROWS, TOP_ROWS};
use oi_core::copy::cases::{
    ODDS_TITLE, RAREST_TITLE, STREAKS_TITLE, TOP_ITEMS_TITLE, kind_copy, per_month,
};
use oi_core::copy::common::LOADING;

const TIERS: usize = 5;

/// The parts of the Cases page below its pills, with data or while it loads.
pub struct CasesSections<R> {
    pub summary: Div,
    /// The streaks and the odds, for cases only.
    pub insights: Option<Div>,
    pub rarity: R,
    pub months: Div,
    pub rarest: Div,
    /// The lists of what was pulled most, what it came from and what came last.
    pub lists: Vec<Div>,
}

impl<R: IntoElement> CasesSections<R> {
    pub fn lay_out(self, window: &Window) -> Div {
        let gap = px(16.0);
        let is_wide = Viewport::of(window).is_large_up();
        let stack = || div().flex().flex_col().gap(gap);
        let side = stack().child(self.months).child(self.rarest);
        let rarity = div().flex().flex_col().child(self.rarity);
        let (figures, lists) = if is_wide {
            let columns = u16::try_from(self.lists.len()).unwrap_or(1);
            (
                div()
                    .grid()
                    .grid_cols(5)
                    .gap(gap)
                    .child(rarity.col_span(2))
                    .child(side.col_span(3)),
                div().grid().grid_cols(columns).items_start().gap(gap),
            )
        } else {
            (stack().child(rarity).child(side), stack())
        };
        stack()
            .flex_none()
            .child(self.summary)
            .children(self.insights)
            .child(figures)
            .child(lists.children(self.lists))
    }
}

fn insights_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Div {
    let viewport = Viewport::of(window);
    let columns = match () {
        () if viewport.is_extra_large_up() => 1,
        () if viewport.is_small_up() => 5,
        () => 2,
    };
    let block = |width, height| skeleton.block(px(width), px(height));
    let streaks = (0..TIERS).map(|_| {
        div()
            .child(block(80.0, 12.0))
            .child(block(40.0, 24.0).mt(px(6.0)))
    });
    let bar = |share| {
        let bar = block(0.0, 10.0).w(relative(share));
        bar.mt(px(8.0)).rounded_full()
    };
    let odds = (0..TIERS).map(|_| {
        div()
            .child(block(112.0, 12.0))
            .child(bar(1.0))
            .child(bar(0.8))
    });
    let streaks = div()
        .grid()
        .grid_cols(columns)
        .gap(px(16.0))
        .children(streaks);
    let odds = div().flex().flex_col().gap(px(20.0)).children(odds);
    insights_frame(
        panel(STREAKS_TITLE, streaks, cx),
        panel(ODDS_TITLE, odds, cx),
        window,
    )
}

/// Everything under the pills: summary, rarity, monthly chart, rarest pulls and the lists.
pub fn cases_body_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Stateful<Div> {
    let copy = kind_copy(DEFAULT_OPENING_KIND);
    let bar = |height| skeleton.block(px(0.0), px(height)).w_full();
    let months = div()
        .child(bar(monthly_bars::HEIGHT).rounded_md())
        .child(bar(16.0).mt(px(6.0)));
    let sections = CasesSections {
        summary: case_summary_skeleton(skeleton, window, cx),
        insights: Some(insights_skeleton(skeleton, window, cx)),
        rarity: rarity_panel_skeleton(skeleton, cx),
        months: panel(per_month(copy), months, cx),
        rarest: panel(
            RAREST_TITLE,
            opening_list_skeleton(RAREST_ROWS, skeleton),
            cx,
        ),
        lists: vec![
            panel(
                TOP_ITEMS_TITLE,
                pulled_list_skeleton(TOP_ROWS, skeleton),
                cx,
            ),
            panel(
                copy.sources,
                pulled_list_skeleton(SOURCE_ROWS, skeleton),
                cx,
            ),
            panel(
                copy.recent,
                opening_list_skeleton(RECENT_ROWS, skeleton),
                cx,
            ),
        ],
    };
    sections
        .lay_out(window)
        .id("loading")
        .role(Role::Status)
        .aria_label(LOADING)
}

/// The page before its first response: banner, pills and body.
pub fn cases_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Div {
    let banner = card(cx)
        .rounded_xl()
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .px(px(16.0))
        .py(px(12.0))
        .child(skeleton.block(px(224.0), px(16.0)))
        .child(skeleton.block(px(112.0), px(28.0)).rounded_md());
    let content = div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .overflow_hidden()
        .pb(px(16.0))
        .child(banner)
        .child(kind_pills_skeleton(DEFAULT_OPENING_KIND, skeleton, cx))
        .child(cases_body_skeleton(skeleton, window, cx));
    rest_of_page(content)
}
