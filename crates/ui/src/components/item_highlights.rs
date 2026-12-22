use super::chip::Chip;
use super::icon::icon;
use super::text::text;
use crate::assets::icons;
use crate::theme::{Colors, TypeScale, colors};
use gpui::{AnyElement, App, Div, FontWeight, Pixels, Role, Stateful, div, prelude::*, px};
use oi_core::copy::items::{more_highlights, tier_description};
use oi_core::items::highlights_types::{HighlightKind, HighlightReason, ItemHighlights};

const TIER_PREFIX: &str = "T";
const TIER_ICON_SIZE: f32 = 12.0;
const BADGE_SIZE: Pixels = px(11.0);
const BADGE_LINE: Pixels = px(16.0);
/// How much of the text's or the accent's colour is in a badge of a lower tier.
const SECOND_TIER_SHARE: f32 = 0.35;
const THIRD_TIER_TEXT: f32 = 0.8;
/// The width of the name column from which a second and a third chip fit.
const SECOND_CHIP: Pixels = px(220.0);
const THIRD_CHIP: Pixels = px(320.0);
const SEPARATOR: &str = ", ";

pub fn kind_icon(kind: HighlightKind) -> &'static str {
    match kind {
        HighlightKind::Float => icons::RULER,
        HighlightKind::Pattern => icons::FINGERPRINT,
        HighlightKind::Craft => icons::STICKER,
    }
}

pub fn tier_label(highlights: &ItemHighlights) -> Option<String> {
    let tier = highlights.tier.as_ref()?;
    Some(format!("{TIER_PREFIX}{}", tier.tier))
}

/// "T1" with a gem. The most valuable tier has the accent, and lower ones fade. `None` without a
/// tier.
pub fn tier_badge(highlights: &ItemHighlights, cx: &App) -> Option<Stateful<Div>> {
    let tier = highlights.tier.as_ref()?;
    let colors = colors(cx);
    let (background, ink, weight) = badge_look(tier.tier, colors);
    let badge = div()
        .id("tier")
        .role(Role::Image)
        .aria_label(tier_description(tier.into()))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.0))
        .rounded(px(4.0))
        .px(px(6.0))
        .py(px(2.0))
        .bg(background)
        .text_size(BADGE_SIZE)
        .line_height(BADGE_LINE)
        .tabular()
        .text_color(ink)
        .font_weight(weight)
        .child(icon(icons::GEM, TIER_ICON_SIZE, ink));
    Some(badge.children(tier_label(highlights).map(text)))
}

fn badge_look(tier: u32, colors: Colors) -> (gpui::Hsla, gpui::Hsla, FontWeight) {
    match tier {
        1 => (
            colors.accent,
            colors.accent_foreground,
            FontWeight::SEMIBOLD,
        ),
        2 => (
            colors.accent.opacity(SECOND_TIER_SHARE),
            colors.foreground,
            FontWeight::MEDIUM,
        ),
        3 => (
            colors.muted,
            colors.foreground.opacity(THIRD_TIER_TEXT),
            FontWeight::NORMAL,
        ),
        _ => (colors.muted, colors.muted_foreground, FontWeight::NORMAL),
    }
}

/// How many chips fit on a line this wide. The rest are counted.
fn visible_chips(width: Pixels) -> usize {
    1 + usize::from(width >= SECOND_CHIP) + usize::from(width >= THIRD_CHIP)
}

fn names(reasons: &[HighlightReason]) -> String {
    let labels: Vec<_> = reasons.iter().map(|reason| reason.label.as_str()).collect();
    labels.join(SEPARATOR)
}

/// The reasons an item stands out, on one line so that a row keeps its height. `others` follow the
/// chips. `None` without either.
pub fn highlight_line(
    highlights: &ItemHighlights,
    others: Option<AnyElement>,
    width: Pixels,
) -> Option<Div> {
    let reasons = highlights.reasons.as_slice();
    if reasons.is_empty() && others.is_none() {
        return None;
    }
    let (shown, hidden) = reasons.split_at(visible_chips(width).min(reasons.len()));
    let chips = shown.iter().enumerate().map(|(index, reason)| {
        let place = div().min_w(px(0.0)).child(reason_chip(index, reason));
        // Only the first gives way, to end in an ellipsis.
        if index == 0 { place } else { place.flex_none() }
    });
    let more = (!hidden.is_empty()).then(|| {
        div()
            .id("more")
            .role(Role::Label)
            .aria_label(names(hidden))
            .flex_none()
            .child(Chip::new("count", more_highlights(hidden.len())))
    });
    let line = div().flex().min_w(px(0.0)).items_center().overflow_hidden();
    Some(
        line.mt(px(4.0))
            .gap(px(4.0))
            .children(chips)
            .children(more)
            .children(others),
    )
}

/// The same on a card, which has room for as many lines as it takes.
pub fn wrapped_highlights(highlights: &ItemHighlights, others: Option<AnyElement>) -> Option<Div> {
    if highlights.reasons.is_empty() && others.is_none() {
        return None;
    }
    let chips = highlights.reasons.iter().enumerate();
    let line = div().flex().flex_wrap().min_w(px(0.0)).items_center();
    Some(
        line.mt(px(4.0))
            .gap(px(4.0))
            .children(chips.map(|(index, reason)| reason_chip(index, reason)))
            .children(others),
    )
}

fn reason_chip(index: usize, reason: &HighlightReason) -> Chip {
    Chip::new(("reason", index), reason.label.clone()).icon(kind_icon(reason.kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wider_name_column_shows_more_chips() {
        let chips = [219.0, 220.0, 319.0, 320.0].map(|width| visible_chips(px(width)));
        assert_eq!(chips, [1, 2, 2, 3]);
    }
}
