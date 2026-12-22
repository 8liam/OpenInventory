use super::checkbox::{Checked, checkbox};
use super::panel::card;
use super::select::{Select, SelectOption};
use super::text::text;
use crate::theme::colors;
use gpui::{App, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px};
use oi_core::items::tradeup_types::TradeUpStatTrakFilter;
use std::rc::Rc;

const TITLE: &str = "Find best EV contracts";
const STAT_TRAK: &str = "StatTrak";
const INCLUDE_STORAGE: &str = "Include storage unit items";
const SELECT_WIDTH: f32 = 160.0;

const fn stat_trak_text(filter: TradeUpStatTrakFilter) -> &'static str {
    match filter {
        TradeUpStatTrakFilter::All => "Include all",
        TradeUpStatTrakFilter::Normal => "Normal only",
        TradeUpStatTrakFilter::StatTrak => "StatTrak only",
    }
}

/// Which skins the search for contracts may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FinderFilters {
    pub stat_trak: TradeUpStatTrakFilter,
    pub include_storage: bool,
}

/// The choices above the found contracts. `on_change` gets all of them, one changed.
pub fn tradeup_finder_controls(
    filters: FinderFilters,
    on_change: impl Fn(FinderFilters, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let on_change = Rc::new(on_change);
    let options: Vec<_> = TradeUpStatTrakFilter::ALL
        .iter()
        .map(|&filter| SelectOption::new(filter, stat_trak_text(filter)))
        .collect();
    let choose = Rc::clone(&on_change);
    let choose = move |stat_trak: &TradeUpStatTrakFilter, window: &mut Window, cx: &mut App| {
        let stat_trak = *stat_trak;
        choose(
            FinderFilters {
                stat_trak,
                ..filters
            },
            window,
            cx,
        );
    };
    let select = Select::new("stat-trak", STAT_TRAK, options, filters.stat_trak, choose);
    let include = move |include_storage: bool, window: &mut Window, cx: &mut App| {
        on_change(
            FinderFilters {
                include_storage,
                ..filters
            },
            window,
            cx,
        );
    };
    let include = Rc::new(include);
    let by_box = Rc::clone(&include);
    let tick_box = checkbox(
        "include-storage",
        Checked::from(filters.include_storage),
        INCLUDE_STORAGE,
        move |&ticked, window, cx| by_box(ticked, window, cx),
        cx,
    );
    let storage = div()
        .id("include-storage-label")
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .cursor_default()
        .child(tick_box)
        .child(text(INCLUDE_STORAGE))
        .on_click(move |_, window, cx| include(!filters.include_storage, window, cx));
    let stat_trak = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .text_color(colors(cx).muted_foreground)
        .child(text(STAT_TRAK))
        .child(div().flex_none().w(px(SELECT_WIDTH)).child(select));
    card(cx)
        .id("finder-controls")
        .role(Role::Region)
        .aria_label(TITLE)
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(16.0))
        .gap_y(px(8.0))
        .p(px(12.0))
        .child(text(TITLE).mr_auto().font_weight(FontWeight::MEDIUM))
        .child(stat_trak)
        .child(storage)
}
