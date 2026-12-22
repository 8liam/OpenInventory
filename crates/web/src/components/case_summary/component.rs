use super::config::{
    FIGURE_CLASS, INTRO_CLASS, KICKER_CLASS, ROOT_CLASS, STAT_CLASS, STAT_LABEL_CLASS,
    STAT_VALUE_CLASS, STATS_CLASS, TOP_CLASS,
};
use crate::dom::local_date;
use leptos::prelude::*;
use oi_core::cases::config::STATTRAK_KINDS;
use oi_core::cases::types::{CaseStats, OpeningKind};
use oi_core::copy::cases::{kind_copy, stats};
use oi_core::copy::common::EMPTY;
use oi_core::utils::format::format_integer;

fn count(value: Option<u32>) -> String {
    value.map_or_else(|| EMPTY.to_owned(), |value| format_integer(value.into()))
}

fn date(value: Option<i64>) -> String {
    value.map_or_else(|| EMPTY.to_owned(), local_date)
}

/// The stats that make sense for the kind. Gold is a case-only idea: no other source drops knives
/// or gloves.
fn tiles(of: &CaseStats) -> Vec<(&'static str, String)> {
    let mut tiles = if of.kind == OpeningKind::Case {
        vec![
            (stats::GOLD, count(Some(of.gold))),
            (stats::TO_FIRST_GOLD, count(of.cases_to_first_gold)),
        ]
    } else {
        vec![
            (stats::FIRST, date(of.first_opened_at)),
            (stats::LATEST, date(of.last_opened_at)),
        ]
    };
    if STATTRAK_KINDS.contains(&of.kind) {
        tiles.push((stats::STAT_TRAK, count(Some(of.stat_trak))));
    }
    tiles
}

/// Headline counter for the selected kind, plus the stats that make sense for it.
#[component]
pub fn CaseSummary(#[prop(into)] stats: Signal<CaseStats>) -> impl IntoView {
    let tile = |(label, value)| {
        view! {
            <div class=STAT_CLASS>
                <dt class=STAT_LABEL_CLASS>{label}</dt>
                <dd class=STAT_VALUE_CLASS>{value}</dd>
            </div>
        }
    };
    view! {
        <section class=ROOT_CLASS>
            <div class=TOP_CLASS>
                <div class=INTRO_CLASS>
                    <p class=KICKER_CLASS>{move || kind_copy(stats.read().kind).headline}</p>
                    <p class=FIGURE_CLASS>{move || format_integer(stats.read().total.into())}</p>
                </div>
                <dl class=STATS_CLASS>
                    {move || tiles(&stats.read()).into_iter().map(tile).collect_view()}
                </dl>
            </div>
        </section>
    }
}
