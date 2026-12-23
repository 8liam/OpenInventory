use crate::components::case_rarity_insights::case_rarity_insights;
use crate::components::case_summary::case_summary;
use crate::components::cases_skeleton::CasesSections;
use crate::components::monthly_bars::MonthlyBars;
use crate::components::opening_list::{opening_list, pulled_list};
use crate::components::panel::panel;
use crate::components::rarity_panel::RarityPanel;
use gpui::{App, Div, Entity, Window, prelude::*};
use oi_core::cases::types::{CaseStats, OpeningKind};
use oi_core::copy::cases::{RAREST_TITLE, TOP_ITEMS_TITLE, kind_copy, per_month};

/// The parts that remember something: the slice under the pointer, and whether the counts are open.
/// They go when another kind comes.
pub struct KindViews {
    rarity: Entity<RarityPanel>,
    months: Entity<MonthlyBars>,
}

impl KindViews {
    pub fn new(stats: &CaseStats, cx: &mut App) -> Self {
        Self {
            rarity: cx.new(|_| RarityPanel::new(stats)),
            months: cx.new(|_| MonthlyBars::new(stats.per_month.clone())),
        }
    }

    pub fn show(&self, stats: &CaseStats, cx: &mut App) {
        self.rarity.update(cx, |rarity, cx| rarity.show(stats, cx));
        self.months.update(cx, |months, cx| {
            months.set_months(stats.per_month.clone(), cx);
        });
    }
}

/// What the history says about one kind of opening.
pub fn kind_body(
    stats: &CaseStats,
    views: &KindViews,
    empty_text: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let copy = kind_copy(stats.kind);
    let is_case = stats.kind == OpeningKind::Case;
    let insights = is_case.then(|| case_rarity_insights(stats, window, cx));
    let sources = (!stats.top_cases.is_empty())
        .then(|| panel(copy.sources, pulled_list(&stats.top_cases, window, cx), cx));
    let lists = [panel(
        TOP_ITEMS_TITLE,
        pulled_list(&stats.top_items, window, cx),
        cx,
    )]
    .into_iter()
    .chain(sources)
    .chain([panel(
        copy.recent,
        opening_list(&stats.recent, empty_text, window, cx),
        cx,
    )]);
    let sections = CasesSections {
        summary: case_summary(stats, window, cx),
        insights,
        rarity: views.rarity.clone(),
        months: panel(per_month(copy), views.months.clone(), cx),
        rarest: panel(
            RAREST_TITLE,
            opening_list(&stats.rarest, empty_text, window, cx),
            cx,
        ),
        lists: lists.collect(),
    };
    sections.lay_out(window)
}
