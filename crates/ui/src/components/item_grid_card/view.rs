use super::config::{
    ATTACHMENT_SIDE, ATTACHMENTS_HEIGHT, BADGE_INSET, BORDER, LOCATION_SEPARATOR,
    NARROW_TICK_PADDING, PADDING, SELECT, TICK_PADDING, WEAPON_LINE, WEAPON_SIZE, WEAPON_TRACKING,
};
use super::wear::split_wear;
use crate::components::checkbox::{Checked, checkbox};
use crate::components::chip::Chip;
use crate::components::data_table::config::{CHECKED_HOVER_SHARE, CHECKED_SHARE};
use crate::components::inspect_button::inspect_button;
use crate::components::item_action::ItemContext;
use crate::components::item_attachments::{
    MAX_STICKERS, charm, note_chip, pictured, play_buttons, sticker,
};
use crate::components::item_highlights::{tier_badge, wrapped_highlights};
use crate::components::item_label::{skin_name, split_item_name};
use crate::components::item_thumb::{ItemThumb, ThumbSize};
use crate::components::panel::card;
use crate::components::spaced_text::spaced_truncated;
use crate::components::text::{text, truncated};
use crate::theme::{TypeScale, colors, tabular_features};
use crate::viewport::Viewport;
use gpui::{App, Div, FontWeight, SharedString, Stateful, Window, div, prelude::*, px};
use oi_core::copy::{common, item_grid_card, items, terminal};
use oi_core::items::attached_value::attached_charms_value;
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::{format_float, format_money};
use std::sync::Arc;

const GROUP: &str = "card";

/// An item and how its card is drawn. The grid adds what a press does.
pub struct Card<'a> {
    pub item: &'a Arc<ListedItem>,
    pub context: &'a ItemContext,
    pub width: f32,
    /// Whether it is ticked; `None` where nothing can be.
    pub ticked: Option<bool>,
    /// Shows the tick box without the pointer on the card, once anything in the grid is ticked.
    pub shows_tick_box: bool,
}

/// The picture, then the name, the price and the highlights, with everything else at the bottom.
pub fn item_grid_card(
    shown: &Card<'_>,
    on_tick: impl Fn(&bool, &mut Window, &mut App) + 'static,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    let item = shown.item;
    let tick_box = shown
        .ticked
        .map(|ticked| tick_box(shown, ticked, on_tick, window, cx));
    let is_ticked = shown.ticked == Some(true);
    let highlights = item.highlights(shown.context.threshold);
    let note = item.note.as_ref().map(|note| note_chip(note));
    let hover = if is_ticked {
        colors.accent.opacity(CHECKED_HOVER_SHARE)
    } else {
        colors.muted
    };
    card(cx)
        // By key and not by place, so that what is open or hovered stays with its card.
        .id(SharedString::from(item.row_key().to_owned()))
        .group(GROUP)
        .relative()
        .flex()
        .flex_none()
        .flex_col()
        .w(px(shown.width))
        .p(px(PADDING))
        .when(shown.ticked.is_some(), |card| {
            card.cursor_pointer().hover(|style| style.bg(hover))
        })
        .when(is_ticked, |card| {
            card.border_color(colors.accent_ink)
                .bg(colors.accent.opacity(CHECKED_SHARE))
        })
        .child(media(shown, cx).children(tick_box))
        .child(names(item, cx))
        .child(figures(shown, cx))
        .children(wrapped_highlights(
            highlights,
            note.map(IntoElement::into_any_element),
        ))
        .children(footer(shown, cx))
}

fn media(shown: &Card<'_>, cx: &App) -> Div {
    let item = shown.item;
    let badge = tier_badge(item.highlights(shown.context.threshold), cx);
    let badge = badge.map(|badge| badge.absolute().top(BADGE_INSET).right(BADGE_INSET));
    let inspect = inspect_button(item, shown.context, cx);
    let inspect = inspect.map(|button| button.absolute().bottom(BADGE_INSET).right(BADGE_INSET));
    div()
        .relative()
        .flex_none()
        .child(ItemThumb {
            url: item.image_url.clone().map(Into::into),
            rarity: item.rarity_color.clone().map(Into::into),
            size: ThumbSize::Card {
                width: shown.width - 2.0 * (PADDING + BORDER),
            },
        })
        .children(badge)
        .children(inspect)
}

fn tick_box(
    shown: &Card<'_>,
    ticked: bool,
    on_tick: impl Fn(&bool, &mut Window, &mut App) + 'static,
    window: &Window,
    cx: &App,
) -> Div {
    let is_shown = ticked || shown.shows_tick_box;
    let padding = if Viewport::of(window).is_small_up() {
        TICK_PADDING
    } else {
        NARROW_TICK_PADDING
    };
    // The keyboard ticks the card itself, so Tab skips the box.
    let tick_box = checkbox("tick", Checked::from(ticked), SELECT, on_tick, cx).tab_stop(false);
    div()
        .absolute()
        .top(BADGE_INSET)
        .left(BADGE_INSET)
        .rounded_sm()
        .bg(colors(cx).background)
        .p(padding)
        .when(!is_shown, |place| {
            place
                .opacity(0.0)
                .group_hover(GROUP, |style| style.opacity(1.0))
        })
        .child(tick_box)
}

fn names(item: &ListedItem, cx: &App) -> Div {
    let muted = colors(cx).muted_foreground;
    let (weapon, skin) = split_item_name(&item.name);
    let (skin, wear) = split_wear(skin, item.wear_name.as_deref());
    let custom_name = item.custom_name.clone().map(SharedString::from);
    let weapon = weapon.filter(|weapon| !weapon.is_empty()).map(|weapon| {
        spaced_truncated(weapon.to_uppercase(), WEAPON_TRACKING)
            .mb(px(2.0))
            .text_size(WEAPON_SIZE)
            .line_height(WEAPON_LINE)
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted)
    });
    let wear = wear.map(|wear| {
        truncated(wear.to_owned())
            .mt(px(2.0))
            .text_size(px(11.0))
            .line_height(px(16.0))
            .text_color(muted)
    });
    div()
        .mt(px(10.0))
        .min_w(px(0.0))
        .children(weapon)
        .child(
            skin_name(skin, custom_name.as_ref(), muted)
                .text_size(px(14.0))
                .line_height(px(17.5))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_normal()
                .text_ellipsis()
                .line_clamp(2),
        )
        .children(wear)
}

fn figures(shown: &Card<'_>, cx: &App) -> Div {
    let Card { item, context, .. } = shown;
    let muted = colors(cx).muted_foreground;
    let quiet = |words: String| {
        text(words)
            .flex_none()
            .type_xs()
            .tabular()
            .text_color(muted)
    };
    let price = item
        .price
        .map(|price| format_money(price, &context.currency));
    let charms = attached_charms_value(item).map(|value| {
        let value = format_money(value, &context.currency);
        // Three figures can be wider than the card. The item's own two stay whole.
        truncated(format!("{}{value}", item_grid_card::CHARMS_VALUE_PREFIX))
            .type_xs()
            .tabular()
            .text_color(muted)
    });
    let status = match &item.terminal {
        Some(state) if state.is_active => Some(terminal::ACTIVE.to_owned()),
        Some(_) => Some(terminal::SEALED.to_owned()),
        None => item.wear.map(format_float),
    };
    div()
        .flex()
        .flex_none()
        .items_baseline()
        .justify_between()
        .gap(px(8.0))
        .mt(px(6.0))
        .child(
            text(price.unwrap_or_else(|| common::EMPTY.to_owned()))
                .flex_none()
                .mono()
                .font_features(tabular_features())
                .text_size(px(14.0))
                .line_height(px(17.5))
                .font_weight(FontWeight::MEDIUM),
        )
        .children(charms)
        .children(status.map(quiet))
}

/// Pushed to the bottom, so attachments and places line up across a row of cards.
fn footer(shown: &Card<'_>, cx: &App) -> Option<Div> {
    let Card { item, context, .. } = shown;
    let plays = play_buttons(item, context);
    let plays = (!plays.is_empty()).then(|| {
        div()
            .flex()
            .flex_wrap()
            .min_w(px(0.0))
            .items_center()
            .gap(px(4.0))
            .children(plays)
    });
    let attachments = attachments(item, context, cx);
    let place = context.show_location.then(|| place(shown, cx));
    if plays.is_none() && attachments.is_none() && place.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_col()
            .min_w(px(0.0))
            .gap(px(6.0))
            .mt_auto()
            .pt(px(8.0))
            .children(attachments)
            .children(plays)
            .children(place),
    )
}

fn attachments(item: &ListedItem, context: &ItemContext, cx: &App) -> Option<Div> {
    let stickers: Vec<_> = pictured(&item.stickers).collect();
    if stickers.is_empty() && item.charms.is_empty() {
        return None;
    }
    let hidden = stickers.len().saturating_sub(MAX_STICKERS);
    let more = (hidden > 0).then(|| Chip::new("more", items::more_highlights(hidden)));
    let stickers = stickers.into_iter().take(MAX_STICKERS).enumerate();
    let charms = item.charms.iter().enumerate();
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.0))
            .max_h(ATTACHMENTS_HEIGHT)
            .overflow_hidden()
            .children(
                stickers
                    .map(|(index, one)| sticker(index, one, ATTACHMENT_SIDE, &context.currency)),
            )
            .children(more)
            .children(
                charms
                    .map(|(index, one)| charm(index, one, ATTACHMENT_SIDE, &context.currency, cx)),
            ),
    )
}

/// The owner, when there are several, and where the item is. Both share one line.
fn place(shown: &Card<'_>, cx: &App) -> Div {
    let account = shown.context.account_name(shown.item).cloned();
    let separator = account.is_some().then(|| div().child(LOCATION_SEPARATOR));
    div()
        .flex()
        .min_w(px(0.0))
        .gap(px(4.0))
        .type_xs()
        .text_color(colors(cx).muted_foreground)
        .children(account.map(truncated))
        .children(separator)
        .child(truncated(shown.item.location_name.clone()))
}
