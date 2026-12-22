use super::disclosure::{DisclosureLook, disclosure};
use super::odds_luck_chart::{odds_luck_chart, tier_color, tier_mark};
use super::panel::panel;
use super::text::{paragraph, text, truncated};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{App, Div, FontWeight, Pixels, Window, div, prelude::*, px};
use oi_core::cases::types::{CaseRarityStat, CaseStats, CaseTier};
use oi_core::copy::cases::{
    NO_CLASSIFIED, NO_RECORDED_PULL, ODDS_TITLE, STREAKS_TITLE, UNCERTAIN_STREAK, unclassified,
    upper_bound,
};
use oi_core::utils::format::format_integer;

/// The tiers as they are listed, rarest last.
const ORDER: [CaseTier; 5] = [
    CaseTier::MilSpec,
    CaseTier::Restricted,
    CaseTier::Classified,
    CaseTier::Covert,
    CaseTier::Gold,
];
const EXPLAINER: &str = "Why “Up to” and “Unknown rarity”?";
const EXPLANATION: [&str; 2] = [
    "Steam did not record the rarity of some openings in your history. If one of those came after your last confirmed pull of a tier, it might have been that tier.",
    "So we cannot say exactly how long ago you last pulled it. “Up to 42” means it was at most 42 cases ago, and may be fewer.",
];
const EXPLANATION_LINE: Pixels = px(20.0);

/// How the streaks are laid out: rows beside the odds, or a grid above them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Streaks {
    Rows,
    Grid { columns: u16 },
}

impl Streaks {
    fn of(viewport: Viewport) -> Self {
        match () {
            () if viewport.is_extra_large_up() => Self::Rows,
            () if viewport.is_small_up() => Self::Grid { columns: 5 },
            () => Self::Grid { columns: 2 },
        }
    }
}

/// How long ago the tier was pulled, and what is not certain about it.
fn streak_words(rarity: &CaseRarityStat) -> (String, Option<&'static str>) {
    let since_last = format_integer(rarity.since_last.into());
    if rarity.uncertain {
        return (upper_bound(&since_last), Some(UNCERTAIN_STREAK));
    }
    (since_last, (!rarity.has_drop).then_some(NO_RECORDED_PULL))
}

fn streak(rarity: &CaseRarityStat, layout: Streaks, cx: &App) -> Div {
    let muted = colors(cx).muted_foreground;
    let (value, note) = streak_words(rarity);
    let term = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .type_xs()
        .text_color(muted)
        .child(tier_mark(tier_color(rarity, cx)))
        .child(truncated(rarity.slice.label.clone()));
    let value = text(value)
        .tabular()
        .text_size(px(20.0))
        .line_height(px(25.0))
        .font_weight(FontWeight::SEMIBOLD);
    let note = note.map(|note| paragraph(note, None).type_xs().text_color(muted));
    match layout {
        // The smaller letters of the name stand on the same line as the value's.
        Streaks::Rows => div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .py(px(12.0))
            .child(
                div()
                    .min_w(px(0.0))
                    .child(term.pt(px(6.0)).pb(px(3.0)))
                    .children(note),
            )
            .child(value.flex_none()),
        Streaks::Grid { .. } => div()
            .min_w(px(0.0))
            .child(term)
            .child(value.mt(px(4.0)))
            .children(note),
    }
}

fn streaks(rarities: &[&CaseRarityStat], layout: Streaks, cx: &App) -> Div {
    let tiers = rarities.iter().map(|rarity| streak(rarity, layout, cx));
    match layout {
        Streaks::Rows => {
            let last = rarities.len().saturating_sub(1);
            let border = colors(cx).border;
            let rows = tiers.enumerate().map(|(index, row)| {
                row.when(index < last, |row| row.border_b_1().border_color(border))
            });
            div().flex().flex_col().children(rows)
        }
        Streaks::Grid { columns } => div()
            .grid()
            .grid_cols(columns)
            .gap(px(16.0))
            .children(tiers),
    }
}

fn explainer(window: &mut Window, cx: &mut App) -> Div {
    let state = window.use_keyed_state("explainer", cx, |_, _| false);
    let is_open = *state.read(cx);
    let toggle = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        state.update(cx, |is_open, cx| {
            *is_open = !*is_open;
            cx.notify();
        });
    };
    let colors = colors(cx);
    let explanation = is_open.then(|| {
        let paragraphs = EXPLANATION.map(|words| paragraph(words, None));
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .mt(px(8.0))
            .children(paragraphs)
    });
    div()
        .mt(px(16.0))
        .border_t_1()
        .border_color(colors.border)
        .pt(px(12.0))
        .type_xs()
        .line_height(EXPLANATION_LINE)
        .text_color(colors.muted_foreground)
        .child(disclosure(
            "why",
            EXPLAINER,
            is_open,
            DisclosureLook::Plain,
            toggle,
            cx,
        ))
        .children(explanation)
}

/// The two panels, beside each other once there is room.
pub fn insights_frame(streaks: Div, odds: Div, window: &Window) -> Div {
    if Viewport::of(window).is_extra_large_up() {
        div()
            .grid()
            .grid_cols(5)
            .gap(px(16.0))
            .child(streaks.col_span(2))
            .child(odds.col_span(3))
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(streaks)
            .child(odds)
    }
}

/// How many cases ago each tier was pulled, and the drops so far beside the published odds.
pub fn case_rarity_insights(stats: &CaseStats, window: &mut Window, cx: &mut App) -> Div {
    let find = |tier| stats.case_rarities.iter().find(|entry| entry.key == tier);
    let rarities: Vec<_> = ORDER.into_iter().filter_map(find).collect();
    let classified = rarities.iter().map(|rarity| rarity.slice.count).sum();
    let excluded = usize::try_from(stats.total.saturating_sub(classified)).unwrap_or(usize::MAX);
    let is_uncertain = rarities.iter().any(|rarity| rarity.uncertain);
    let explainer = is_uncertain.then(|| explainer(window, cx));
    let layout = Streaks::of(Viewport::of(window));
    let muted = colors(cx).muted_foreground;
    let streaks = div()
        .child(streaks(&rarities, layout, cx))
        .children(explainer);
    let odds = if classified > 0 {
        odds_luck_chart(&rarities, classified, window, cx)
    } else {
        paragraph(NO_CLASSIFIED, None).type_sm().text_color(muted)
    };
    let excluded = (excluded > 0).then(|| {
        paragraph(unclassified(excluded), None)
            .mt(px(16.0))
            .type_xs()
            .text_color(muted)
    });
    let odds = div().child(odds).children(excluded);
    insights_frame(
        panel(STREAKS_TITLE, streaks, cx).self_start().w_full(),
        panel(ODDS_TITLE, odds, cx),
        window,
    )
}

#[cfg(test)]
mod tests {
    use super::{Streaks, streak_words};
    use crate::viewport::Viewport;
    use gpui::px;
    use oi_core::cases::types::{CaseRarityStat, CaseTier, RaritySlice};

    #[test]
    fn a_streak_says_what_is_not_certain_about_it() {
        let words = |since_last, has_drop, uncertain| {
            streak_words(&CaseRarityStat {
                key: CaseTier::Gold,
                slice: RaritySlice {
                    label: "Gold".to_owned(),
                    color: "d4af37".to_owned(),
                    count: 0,
                },
                since_last,
                has_drop,
                uncertain,
            })
        };
        assert_eq!(words(1412, true, false), ("1,412".to_owned(), None));
        assert_eq!(
            words(8, true, true),
            ("Up to 8".to_owned(), Some("Unknown rarity in streak"))
        );
        assert_eq!(
            words(8, false, false),
            ("8".to_owned(), Some("No confirmed pull"))
        );
        assert_eq!(
            words(8, false, true),
            ("Up to 8".to_owned(), Some("Unknown rarity in streak"))
        );
    }

    #[test]
    fn the_streaks_are_rows_only_beside_the_odds() {
        let of = |width| Streaks::of(Viewport::new(px(width)));
        assert!(of(1280.0) == Streaks::Rows);
        assert!(of(1279.0) == Streaks::Grid { columns: 5 });
        assert!(of(639.0) == Streaks::Grid { columns: 2 });
    }
}
