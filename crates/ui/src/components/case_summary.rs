use super::skeleton::Skeleton;
use super::spaced_text::{kicker, spaced};
use super::text::text;
use crate::platform::local_date;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{App, Div, Pixels, Window, div, prelude::*, px};
use oi_core::cases::config::STATTRAK_KINDS;
use oi_core::cases::types::{CaseStats, OpeningKind};
use oi_core::copy::cases::{kind_copy, stats};
use oi_core::copy::common::EMPTY;
use oi_core::utils::format::format_integer;

const STATS_WIDTH: Pixels = px(256.0);
const FIGURE_TRACKING: f32 = -0.03;
const FIGURE_LINE: f32 = 0.9;
const STAT_ROWS: usize = 3;

/// How the summary is laid out. It follows the page's own width, not the window's.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sizes {
    figure: f32,
    /// The stats beside the figure instead of under it.
    is_row: bool,
    skeleton_height: f32,
}

impl Sizes {
    fn for_width(width: Pixels) -> Self {
        let is_wide = width >= px(448.0);
        Self {
            figure: if is_wide { 72.0 } else { 52.0 },
            is_row: width >= px(672.0),
            skeleton_height: if is_wide { 64.0 } else { 48.0 },
        }
    }

    fn of(window: &Window) -> Self {
        Self::for_width(Viewport::of(window).content_width())
    }
}

/// The stats that make sense for the kind. Gold is a case-only idea: no other source drops knives
/// or gloves.
fn tiles(of: &CaseStats, format_date: impl Fn(i64) -> String) -> Vec<(&'static str, String)> {
    let count = |value: Option<u32>| {
        value.map_or_else(|| EMPTY.to_owned(), |value| format_integer(value.into()))
    };
    let date = |value: Option<i64>| value.map_or_else(|| EMPTY.to_owned(), &format_date);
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

fn frame(sizes: Sizes, intro: Div, labels: Div, values: Div, cx: &App) -> Div {
    let stats = div()
        .flex()
        .gap(px(16.0))
        .type_xs()
        .child(labels)
        .child(values);
    let frame = div()
        .flex()
        .flex_none()
        .gap(px(20.0))
        .border_b_1()
        .border_color(colors(cx).border_strong)
        .pb(px(20.0))
        .child(intro);
    if sizes.is_row {
        let stats = stats.flex_none().w(STATS_WIDTH);
        frame.items_end().justify_between().child(stats)
    } else {
        frame.flex_col().child(stats)
    }
}

fn column() -> Div {
    div().flex().flex_col().gap(px(6.0))
}

/// Headline counter for the kind on screen, plus the stats that make sense for it.
pub fn case_summary(of: &CaseStats, window: &Window, cx: &App) -> Div {
    let sizes = Sizes::of(window);
    let muted = colors(cx).muted_foreground;
    let tiles = tiles(of, |at| local_date(at, cx));
    let (labels, values): (Vec<_>, Vec<_>) = tiles
        .into_iter()
        .map(|(label, value)| (text(label), text(value)))
        .unzip();
    let figure = spaced(format_integer(of.total.into()), FIGURE_TRACKING)
        .mt(px(12.0))
        .figure()
        .text_size(px(sizes.figure))
        .line_height(px((sizes.figure * FIGURE_LINE).round()));
    let intro = div()
        .min_w(px(0.0))
        .child(kicker(kind_copy(of.kind).headline, muted))
        .child(figure);
    let labels = column().text_color(muted).children(labels);
    let values = column().mono().children(values);
    frame(sizes, intro, labels, values, cx)
}

pub fn case_summary_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Div {
    let sizes = Sizes::of(window);
    let block = |width, height| skeleton.block(px(width), px(height));
    let blocks = |width| column().children((0..STAT_ROWS).map(move |_| block(width, 16.0)));
    let intro = div()
        .child(block(96.0, 14.0))
        .child(block(128.0, sizes.skeleton_height).mt(px(12.0)));
    frame(sizes, intro, blocks(80.0), blocks(48.0), cx)
}

#[cfg(test)]
mod tests {
    use super::{Sizes, tiles};
    use gpui::px;
    use oi_core::cases::types::{CaseStats, KindCounts, OpeningKind};

    fn stats(kind: OpeningKind) -> CaseStats {
        CaseStats {
            kind,
            kind_counts: KindCounts::default(),
            total: 1200,
            gold: 2,
            stat_trak: 1034,
            first_opened_at: Some(7),
            last_opened_at: None,
            cases_since_gold: None,
            cases_to_first_gold: None,
            rarity: Vec::new(),
            case_rarities: Vec::new(),
            rarest: Vec::new(),
            top_items: Vec::new(),
            top_cases: Vec::new(),
            per_month: Vec::new(),
            recent: Vec::new(),
        }
    }

    #[test]
    fn each_kind_has_the_stats_that_make_sense_for_it() {
        let tiles = |kind| tiles(&stats(kind), |at| format!("day {at}"));
        let own = |label, value: &str| (label, value.to_owned());
        assert_eq!(
            tiles(OpeningKind::Case),
            [
                own("Gold", "2"),
                own("Cases to first gold", "—"),
                own("StatTrak", "1,034"),
            ]
        );
        assert_eq!(
            tiles(OpeningKind::Souvenir),
            [
                own("First", "day 7"),
                own("Latest", "—"),
                own("StatTrak", "1,034"),
            ]
        );
        for kind in [
            OpeningKind::Capsule,
            OpeningKind::TradeUp,
            OpeningKind::Drop,
        ] {
            assert_eq!(tiles(kind), [own("First", "day 7"), own("Latest", "—")]);
        }
    }

    #[test]
    fn the_stats_move_beside_the_figure_when_there_is_room() {
        let sizes = |width| Sizes::for_width(px(width));
        assert_eq!((sizes(447.0).figure, sizes(447.0).is_row), (52.0, false));
        assert_eq!((sizes(448.0).figure, sizes(671.0).is_row), (72.0, false));
        assert!(sizes(672.0).is_row);
    }
}
