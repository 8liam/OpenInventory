use super::config::{
    DISPLAY_ORDER, EMPTY_CLASS, EXPLAINER_BODY_CLASS, EXPLAINER_CLASS, EXPLAINER_SUMMARY_CLASS,
    GRID_CLASS, ODDS_PANEL_CLASS, STREAK_CLASS, STREAK_DOT_CLASS, STREAK_LIST_CLASS,
    STREAK_NOTE_CLASS, STREAK_TERM_CLASS, STREAK_VALUE_CLASS, STREAKS_PANEL_CLASS,
    UNCLASSIFIED_CLASS, UPPER_BOUND_BODY, UPPER_BOUND_SUMMARY,
};
use crate::components::odds_luck_chart::OddsLuckChart;
use crate::components::panel::Panel;
use crate::dom::data_color;
use leptos::prelude::*;
use oi_core::cases::types::{CaseRarityStat, CaseStats};
use oi_core::copy::cases::{
    NO_CLASSIFIED, NO_RECORDED_PULL, ODDS_TITLE, STREAKS_TITLE, UNCERTAIN_STREAK, unclassified,
    upper_bound,
};
use oi_core::utils::format::format_integer;

fn streak(rarity: &CaseRarityStat) -> impl IntoView + use<> {
    let since_last = format_integer(rarity.since_last.into());
    let (value, note) = if rarity.uncertain {
        (upper_bound(&since_last), Some(UNCERTAIN_STREAK))
    } else {
        (since_last, (!rarity.has_drop).then_some(NO_RECORDED_PULL))
    };
    view! {
        <div class=STREAK_CLASS>
            <dt class=STREAK_TERM_CLASS>
                <span
                    class=STREAK_DOT_CLASS
                    style:background-color=data_color(&format!("#{}", rarity.slice.color))
                    aria-hidden="true"
                ></span>
                {rarity.slice.label.clone()}
            </dt>
            <dd class=STREAK_VALUE_CLASS>{value}</dd>
            {note.map(|note| view! { <dd class=STREAK_NOTE_CLASS>{note}</dd> })}
        </div>
    }
}

/// Exact-tier streaks and observed case drops beside published reference odds.
#[component]
pub fn CaseRarityInsights(#[prop(into)] stats: Signal<CaseStats>) -> impl IntoView {
    let rarities = Memo::new(move |_| {
        let stats = stats.read();
        let find = |tier| stats.case_rarities.iter().find(|entry| entry.key == tier);
        DISPLAY_ORDER
            .into_iter()
            .filter_map(find)
            .cloned()
            .collect::<Vec<_>>()
    });
    let classified = Memo::new(move |_| {
        let rarities = rarities.read();
        rarities
            .iter()
            .map(|rarity| rarity.slice.count)
            .sum::<u32>()
    });
    let excluded = Memo::new(move |_| stats.read().total.saturating_sub(classified.get()));
    // Whether each part is there, on its own: new numbers must not close an open explanation.
    let has_uncertain = Memo::new(move |_| rarities.read().iter().any(|rarity| rarity.uncertain));
    let has_classified = Memo::new(move |_| classified.get() > 0);

    let explainer = move || {
        has_uncertain.get().then(|| {
            view! {
                <details class=EXPLAINER_CLASS>
                    <summary class=EXPLAINER_SUMMARY_CLASS>{UPPER_BOUND_SUMMARY}</summary>
                    <div class=EXPLAINER_BODY_CLASS>
                        {UPPER_BOUND_BODY
                            .map(|paragraph| view! { <p>{paragraph}</p> })
                            .collect_view()}
                    </div>
                </details>
            }
        })
    };
    let odds = move || {
        if has_classified.get() {
            view! { <OddsLuckChart rarities=rarities total=classified /> }.into_any()
        } else {
            view! { <p class=EMPTY_CLASS>{NO_CLASSIFIED}</p> }.into_any()
        }
    };
    let excluded_note = move || {
        let excluded = usize::try_from(excluded.get()).unwrap_or(usize::MAX);
        (excluded > 0).then(|| view! { <p class=UNCLASSIFIED_CLASS>{unclassified(excluded)}</p> })
    };
    view! {
        <div class=GRID_CLASS>
            <Panel title=STREAKS_TITLE class=STREAKS_PANEL_CLASS>
                <dl class=STREAK_LIST_CLASS>
                    {move || rarities.read().iter().map(streak).collect_view()}
                </dl>
                {explainer}
            </Panel>
            <Panel title=ODDS_TITLE class=ODDS_PANEL_CLASS>
                {odds}
                {excluded_note}
            </Panel>
        </div>
    }
}
