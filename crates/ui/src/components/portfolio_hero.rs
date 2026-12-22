use super::change_line::change_line;
use super::history_panel::HistoryPanel;
use super::skeleton::Skeleton;
use super::spaced_text::{Piece, SpacedText, kicker};
use super::text::{named, paragraph, text};
use super::{history_panel, value_chart};
use crate::theme::{TypeScale, colors, fonts};
use crate::viewport::Viewport;
use gpui::{App, Div, Entity, Pixels, SharedString, Window, div, prelude::*, px};
use oi_core::copy::dashboard::{
    CHARMS, CHARMS_DETAIL, HISTORY_EMPTY, INVENTORY, ITEMS, STORAGE, TOTAL_VALUE,
};
use oi_core::items::dashboard_types::{Dashboard, DashboardTotals};
use oi_core::utils::format::{format_integer, format_money, format_money_parts};

/// Below this many points the history chart has nothing useful to show: two snapshots plus the
/// live value.
const MIN_HISTORY_POINTS: usize = 3;
const STATS_WIDTH: Pixels = px(288.0);
/// Letter spacing of money set like a ledger.
const FIGURE_TRACKING: f32 = -0.03;
/// The currency sign: smaller, raised, muted. Whole units read first.
const SIGN_SCALE: f32 = 0.42;
const SIGN_RAISE: f32 = 0.62;
const SIGN_GAP: f32 = 0.06;
/// The figure's line, as a part of its size.
const FIGURE_LINE: f32 = 1.45;

/// How the top of the page is laid out. It follows the page's own width, not the window's: the
/// sidebar narrows it on tablets.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sizes {
    figure: f32,
    /// The split of the total beside the figure instead of under it.
    is_row: bool,
    skeleton: (f32, f32),
}

impl Sizes {
    fn for_width(width: Pixels) -> Self {
        let (figure, is_row, skeleton) = match f32::from(width) {
            width if width >= 1024.0 => (120.0, true, (384.0, 80.0)),
            width if width >= 768.0 => (96.0, true, (384.0, 80.0)),
            width if width >= 448.0 => (72.0, false, (288.0, 64.0)),
            _ => (52.0, false, (224.0, 48.0)),
        };
        Self {
            figure,
            is_row,
            skeleton,
        }
    }

    fn of(window: &Window) -> Self {
        Self::for_width(Viewport::of(window).content_width())
    }

    fn top(self) -> Div {
        let top = div().flex().gap(px(24.0)).pb(px(20.0));
        if self.is_row {
            top.items_end().justify_between()
        } else {
            top.flex_col()
        }
    }

    fn stats(self) -> Div {
        let stats = div().flex().gap(px(16.0)).type_xs();
        if self.is_row {
            stats.flex_none().w(STATS_WIDTH)
        } else {
            stats
        }
    }
}

/// A money amount set like a ledger: serif, lining, tabular, with its sign and cents muted.
pub fn money_figure(amount: f64, currency: &str, cx: &App) -> Div {
    let muted = colors(cx).muted_foreground;
    let parts = format_money_parts(amount, currency);
    let sign = Piece {
        scale: SIGN_SCALE,
        raise: SIGN_RAISE,
        gap: SIGN_GAP,
        ..Piece::new(parts.sign, 0.0).colored(muted)
    };
    let whole = Piece::new(parts.whole, FIGURE_TRACKING);
    let fraction = Piece::new(parts.fraction, FIGURE_TRACKING).colored(muted);
    named(&format_money(amount, currency).into())
        .flex()
        .figure()
        .child(SpacedText::new([sign, whole, fraction]))
}

/// How the total splits; charms are listed only when they are worth something.
fn stats(totals: &DashboardTotals, currency: &str) -> Vec<(&'static str, String, Option<String>)> {
    let money = |amount| format_money(amount, currency);
    let units = format!("{}/{} units", totals.units_loaded, totals.units_total);
    let mut stats = vec![
        (INVENTORY, money(totals.inventory_value), None),
        (STORAGE, money(totals.storage_value), Some(units)),
        (ITEMS, format_integer(totals.item_count.into()), None),
    ];
    if totals.charms_value > 0.0 {
        let detail = CHARMS_DETAIL.to_owned();
        stats.push((CHARMS, money(totals.charms_value), Some(detail)));
    }
    stats
}

/// The page's focal point: total value as a ledger figure, its movement, the split, and the
/// history line.
pub fn portfolio_hero(
    dashboard: &Dashboard,
    currency: &str,
    history: &Entity<HistoryPanel>,
    window: &Window,
    cx: &App,
) -> Div {
    let colors = colors(cx);
    let sizes = Sizes::of(window);
    let figure = money_figure(dashboard.totals.value, currency, cx)
        .mt(px(16.0))
        .text_size(px(sizes.figure))
        .line_height(px(sizes.figure * FIGURE_LINE));
    let change = change_line(dashboard.change, currency, cx);
    let (labels, values): (Vec<_>, Vec<_>) = stats(&dashboard.totals, currency)
        .into_iter()
        .map(|(label, value, detail)| {
            let detail = detail.map(|detail| {
                text(SharedString::from(detail))
                    .font_family(fonts::SANS)
                    .text_color(colors.muted_foreground)
            });
            let value = div().flex().gap(px(8.0)).mono().child(text(value));
            (text(label), value.children(detail))
        })
        .unzip();
    let column = || div().flex().flex_col().gap(px(6.0));
    let chart = if dashboard.history.len() >= MIN_HISTORY_POINTS {
        history.clone().into_any_element()
    } else {
        div()
            .py(px(40.0))
            .text_center()
            .text_color(colors.muted_foreground)
            .child(paragraph(HISTORY_EMPTY, None))
            .into_any_element()
    };
    div()
        .child(
            sizes
                .top()
                .child(
                    div()
                        .min_w(px(0.0))
                        .child(kicker(TOTAL_VALUE, colors.muted_foreground))
                        .child(figure)
                        .child(change.mt(px(16.0)).min_h(px(20.0))),
                )
                .child(
                    sizes
                        .stats()
                        .child(
                            column()
                                .text_color(colors.muted_foreground)
                                .children(labels),
                        )
                        .child(column().children(values)),
                ),
        )
        .child(div().border_y_1().border_color(colors.border).child(chart))
}

/// The same boxes: kicker and figure, the split, the filters and the chart.
pub fn portfolio_hero_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Div {
    const STAT_ROWS: usize = 3;
    let sizes = Sizes::of(window);
    let block = |width, height| skeleton.block(px(width), px(height));
    let column = |width| {
        let blocks = (0..STAT_ROWS).map(move |_| block(width, 16.0));
        div().flex().flex_col().gap(px(6.0)).children(blocks)
    };
    let (width, height) = sizes.skeleton;
    let intro = div()
        .child(block(80.0, 14.0))
        .child(block(width, height).mt(px(16.0)))
        .child(div().mt(px(16.0)).min_h(px(20.0)));
    let pills = |count, width| {
        let pills = (0..count).map(move |_| block(width, 28.0).rounded_md());
        div().flex().flex_wrap().gap(px(6.0)).children(pills)
    };
    let toolbar = history_panel::toolbar()
        .child(pills(history_panel::HistorySeries::ALL.len(), 80.0))
        .child(pills(history_panel::HistoryRange::ALL.len(), 44.0));
    let chart = div()
        .h(px(value_chart::HEIGHT))
        .rounded_md()
        .bg(skeleton.color());
    div()
        .child(
            sizes
                .top()
                .child(intro)
                .child(sizes.stats().child(column(64.0)).child(column(112.0))),
        )
        .child(
            history_panel::frame()
                .border_y_1()
                .border_color(colors(cx).border)
                .child(toolbar)
                .child(chart),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_figure_grows_with_the_page_and_the_split_moves_beside_it() {
        let sizes = |width| Sizes::for_width(px(width));
        assert_eq!((sizes(358.0).figure, sizes(358.0).is_row), (52.0, false));
        assert_eq!((sizes(752.0).figure, sizes(752.0).is_row), (72.0, false));
        assert_eq!((sizes(768.0).figure, sizes(768.0).is_row), (96.0, true));
        assert_eq!((sizes(1168.0).figure, sizes(1168.0).is_row), (120.0, true));
    }

    #[test]
    fn charms_are_listed_only_when_they_are_worth_something() {
        let mut totals = DashboardTotals {
            value: 12.0,
            item_count: 1200,
            inventory_value: 10.0,
            storage_value: 2.0,
            charms_value: 0.0,
            units_loaded: 1,
            units_total: 4,
        };
        let lists_charms =
            |totals: &DashboardTotals| stats(totals, "USD").iter().any(|stat| stat.0 == CHARMS);
        assert!(!lists_charms(&totals));
        totals.charms_value = 5.7;
        assert!(lists_charms(&totals));
        let units = stats(&totals, "USD").swap_remove(1);
        assert_eq!(units.2.as_deref(), Some("1/4 units"));
    }
}
