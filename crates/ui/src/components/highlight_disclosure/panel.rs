use super::config::{
    CHARM_PREFIX, CHARMS, CLOSE, CLOSE_ICON_SIZE, CLOSE_SIDE, FLOAT, FLOAT_DIGITS,
    REASON_ICON_SIZE, REASONS_HEADING, SEED, STICKER_PREFIX, STICKERS,
};
use crate::assets::icons;
use crate::components::button::pressable;
use crate::components::icon::icon;
use crate::components::item_highlights::kind_icon;
use crate::components::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, FocusHandle, FontWeight, Stateful, Window, div, prelude::*, px};
use oi_core::copy::items::tier_rank;
use oi_core::items::highlights_types::ItemHighlights;
use oi_core::items::listed_item::ListedItem;

/// The item's name and tier, with the button that closes the panel.
pub fn heading(
    item: &ListedItem,
    highlights: &ItemHighlights,
    close_focus: &FocusHandle,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let colors = colors(cx);
    let rank = highlights.tier.as_ref().map(|tier| {
        paragraph(tier_rank(tier.into()), None)
            .mt(px(2.0))
            .text_color(colors.muted_foreground)
    });
    let close = pressable("close", CLOSE, cx)
        .track_focus(close_focus)
        .debug_selector(|| format!("text:{CLOSE}"))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(CLOSE_SIDE)
        .mt(px(-4.0))
        .mr(px(-4.0))
        .rounded_md()
        .hover(|style| style.bg(colors.muted))
        .child(icon(icons::X, CLOSE_ICON_SIZE, colors.muted_foreground))
        .on_click(move |_, window, cx| on_close(window, cx));
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .min_w(px(0.0))
                .child(
                    paragraph(item.name.clone(), None)
                        .type_sm()
                        .font_weight(FontWeight::MEDIUM),
                )
                .children(rank),
        )
        .child(close)
}

pub fn reasons(highlights: &ItemHighlights, cx: &App) -> Option<Div> {
    let muted = colors(cx).muted_foreground;
    let reasons = highlights.reasons.iter().map(|reason| {
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(icon(kind_icon(reason.kind), REASON_ICON_SIZE, muted))
            .child(text(reason.label.clone()))
    });
    let heading = text(REASONS_HEADING)
        .font_weight(FontWeight::MEDIUM)
        .text_color(muted);
    let list = div().flex().flex_col().gap(px(4.0)).mt(px(4.0));
    (!highlights.reasons.is_empty()).then(|| div().child(heading).child(list.children(reasons)))
}

/// The seed, the exact float and what is on the item, in two columns.
pub fn details(item: &ListedItem, cx: &App) -> Stateful<Div> {
    let muted = colors(cx).muted_foreground;
    let seed = item.paint_seed.map(|seed| (SEED, vec![format!("#{seed}")]));
    let float = item
        .wear
        .map(|wear| (FLOAT, vec![format!("{wear:.FLOAT_DIGITS$}")]));
    let named = |label, prefix: &str, names: Vec<&String>| {
        let names: Vec<_> = names
            .into_iter()
            .map(|name| name.replacen(prefix, "", 1))
            .collect();
        (!names.is_empty()).then_some((label, names))
    };
    let stickers = item.stickers.iter().map(|sticker| &sticker.name).collect();
    let charms = item.charms.iter().map(|charm| &charm.name).collect();
    let lines: Vec<_> = [
        seed,
        float,
        named(STICKERS, STICKER_PREFIX, stickers),
        named(CHARMS, CHARM_PREFIX, charms),
    ]
    .into_iter()
    .flatten()
    .collect();
    // Every line has the longest name in it, unseen, so that all values start at the same place.
    let widest = lines
        .iter()
        .map(|(label, _)| *label)
        .max_by_key(|label| label.len());
    let lines = lines.into_iter().map(|(label, values)| {
        let name = div()
            .relative()
            .flex_none()
            .child(text(widest.unwrap_or(label)).invisible().h(px(0.0)))
            .child(text(label).text_color(muted));
        let values = values
            .into_iter()
            .map(|value| paragraph(value, None).tabular());
        div()
            .flex()
            .gap(px(12.0))
            .child(name)
            .child(div().flex_1().min_w(px(0.0)).children(values))
    });
    div()
        .id("details")
        .flex()
        .flex_col()
        .gap(px(4.0))
        .children(lines)
}
