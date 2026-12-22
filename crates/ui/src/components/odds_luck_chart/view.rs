use super::words::{ALL_NORMAL, Words, verdict};
use crate::components::text::{paragraph, text};
use crate::theme::{Theme, TypeScale, colors, safe_data_color};
use crate::viewport::Viewport;
use gpui::{
    App, Div, FontWeight, Hsla, Pixels, Role, Stateful, Window, div, prelude::*, px, relative,
};
use oi_core::cases::config::case_drop_odds;
use oi_core::cases::config::luck_axis::NORMAL_RANGE;
use oi_core::cases::odds_luck::{axis_position, compare_to_odds};
use oi_core::cases::odds_luck_types::{LuckStatus, OddsLuck};
use oi_core::cases::types::CaseRarityStat;

const CAPTION: &str = "The shaded area is the normal range of luck for that tier.";

const NAME_WIDTH: Pixels = px(112.0);
const NUMBERS_WIDTH: Pixels = px(104.0);
const STATUS_WIDTH: Pixels = px(120.0);
const COLUMN_GAP: Pixels = px(16.0);
const ROW_GAP: Pixels = px(4.0);

const PLOT_HEIGHT: Pixels = px(36.0);
const DOT_SIDE: f32 = 14.0;
const STEM_HEIGHT: f32 = 2.0;
const STEM_OPACITY: f32 = 0.6;
const BAND_OPACITY: f32 = 0.1;
const CENTRE_OPACITY: f32 = 0.35;
const MARK_SIDE: Pixels = px(10.0);

/// Where a word stands on the axis.
#[derive(Clone, Copy)]
enum Place {
    Start,
    /// Its middle, as a part of the axis.
    At(f32),
    End,
}

const AXIS: [(&str, Place); 5] = [
    ("Far fewer", Place::Start),
    ("Fewer", Place::At(0.25)),
    ("As expected", Place::At(0.5)),
    ("More", Place::At(0.75)),
    ("Far more", Place::End),
];

/// A place on the axis, 0 to 1.
#[expect(clippy::cast_possible_truncation, reason = "a part of a width")]
fn share(position: f64) -> f32 {
    (position / 100.0) as f32
}

/// The coloured dot before a tier's name.
pub fn tier_mark(color: Hsla) -> Div {
    div().flex_none().size(MARK_SIDE).rounded_full().bg(color)
}

pub fn tier_color(rarity: &CaseRarityStat, cx: &App) -> Hsla {
    let color = safe_data_color(&format!("#{}", rarity.slice.color));
    cx.global::<Theme>().chart_color(Some(&color))
}

/// The normal range as a band, and how far from its middle this tier's count is.
fn plot(luck: &OddsLuck, color: Hsla, cx: &App) -> Div {
    let colors = colors(cx);
    let (from, to) = (
        share(axis_position(-NORMAL_RANGE)),
        share(axis_position(NORMAL_RANGE)),
    );
    let (centre, position) = (share(axis_position(0.0)), share(luck.position));
    let middle = |height: f32| (PLOT_HEIGHT - px(height)) / 2.0;
    div()
        .relative()
        .h(PLOT_HEIGHT)
        .child(
            div()
                .absolute()
                .top(px(8.0))
                .bottom(px(8.0))
                .left(relative(from))
                .w(relative(to - from))
                .rounded_md()
                .bg(colors.foreground.opacity(BAND_OPACITY)),
        )
        .child(
            div()
                .absolute()
                .top(px(4.0))
                .bottom(px(4.0))
                .left(relative(centre))
                .w(px(1.0))
                .bg(colors.foreground.opacity(CENTRE_OPACITY)),
        )
        .child(
            div()
                .absolute()
                .top(middle(STEM_HEIGHT))
                .h(px(STEM_HEIGHT))
                .left(relative(centre.min(position)))
                .w(relative((position - centre).abs()))
                .rounded_full()
                .bg(color)
                .opacity(STEM_OPACITY),
        )
        .child(
            div()
                .absolute()
                .top(middle(DOT_SIDE))
                .left(relative(position))
                .ml(px(-DOT_SIDE / 2.0))
                .size(px(DOT_SIDE))
                .rounded_full()
                .border_2()
                .border_color(colors.background)
                .bg(color),
        )
}

fn row(rarity: &CaseRarityStat, luck: &OddsLuck, window: &Window, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let color = tier_color(rarity, cx);
    let words = Words::of(rarity, luck);
    let label = &rarity.slice.label;
    let row = div()
        .id(rarity.key.as_str())
        .role(Role::Group)
        .aria_label(words.name(label))
        .border_b_1()
        .border_color(colors.border)
        .py(px(8.0));
    let name = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .type_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(tier_mark(color))
        .child(text(label.clone()));
    let numbers = div()
        .tabular()
        .type_xs()
        .text_color(colors.muted_foreground)
        .child(
            text(words.pulled)
                .type_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.foreground),
        )
        .child(text(words.expected));
    let plot = plot(luck, color, cx);
    if !Viewport::of(window).is_small_up() {
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(COLUMN_GAP)
            .child(name.min_w(px(0.0)))
            .child(numbers.flex_none().text_right());
        return row.child(head).child(plot);
    }
    let status = text(words.status).type_xs();
    let status = if luck.status == LuckStatus::Normal {
        status.text_color(colors.muted_foreground)
    } else {
        status.font_weight(FontWeight::MEDIUM)
    };
    row.flex()
        .items_center()
        .gap(COLUMN_GAP)
        .child(name.flex_none().w(NAME_WIDTH))
        .child(numbers.flex_none().w(NUMBERS_WIDTH))
        .child(plot.flex_1().min_w(px(0.0)))
        .child(status.flex_none().w(STATUS_WIDTH).text_right())
}

fn axis(cx: &App) -> Div {
    let words = AXIS.map(|(words, place)| {
        let word = text(words).flex_none().whitespace_nowrap();
        match place {
            Place::Start => word.absolute().left_0(),
            Place::End => word.absolute().right_0(),
            // Text has no width before it is drawn, so it hangs over both sides of nothing.
            Place::At(middle) => div()
                .absolute()
                .left(relative(middle))
                .w(px(0.0))
                .flex()
                .justify_center()
                .child(word),
        }
    });
    div()
        .relative()
        .h(px(20.0))
        .ml(NAME_WIDTH + NUMBERS_WIDTH + COLUMN_GAP * 2.0)
        .mr(STATUS_WIDTH + COLUMN_GAP)
        .type_tab()
        .text_color(colors(cx).muted_foreground)
        .children(words)
}

/// One row per tier: how far the count sits from what the published odds predict.
pub fn odds_luck_chart(rarities: &[&CaseRarityStat], total: u32, window: &Window, cx: &App) -> Div {
    let luck = |rarity: &CaseRarityStat| {
        compare_to_odds(rarity.slice.count, total, case_drop_odds(rarity.key))
    };
    let rows: Vec<_> = rarities
        .iter()
        .map(|rarity| (*rarity, luck(rarity)))
        .collect();
    let drawn = rows
        .iter()
        .map(|(rarity, luck)| row(rarity, luck, window, cx));
    let drawn: Vec<_> = drawn.collect();
    let axis = Viewport::of(window).is_small_up().then(|| axis(cx));
    let verdict = verdict(rows);
    let is_calm = verdict == ALL_NORMAL;
    let note = |words: String| {
        paragraph(words, None)
            .type_xs()
            .text_color(colors(cx).muted_foreground)
    };
    let verdict = note(verdict).pt(px(12.0)).when(is_calm, |verdict| {
        verdict
            .font_weight(FontWeight::MEDIUM)
            .text_color(colors(cx).foreground)
    });
    div()
        .flex()
        .flex_col()
        .gap(ROW_GAP)
        .children(drawn)
        .children(axis)
        .child(note(CAPTION.to_owned()).pt(px(8.0)))
        .child(verdict)
}
