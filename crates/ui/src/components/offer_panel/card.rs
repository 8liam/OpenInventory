use super::config::{
    ARROW_SIZE, CENTS_PER_UNIT, CHARGE_CURRENCY, FACT_LINE, META_SIZE, PICTURE_SIDE, SEPARATOR,
    WEAPON_LINE, WEAPON_SIZE, WEAPON_TRACKING,
};
use crate::assets::icons;
use crate::components::icon::icon;
use crate::components::item_label::split_item_name;
use crate::components::item_thumb::{ItemThumb, ThumbSize};
use crate::components::spaced_text::spaced_truncated;
use crate::components::text::{paragraph, text};
use crate::theme::{Theme, TypeScale, colors, safe_data_color};
use gpui::{App, Div, FontWeight, div, prelude::*, px};
use oi_core::copy::terminal::{MARKET_VALUE, TERMINAL_PRICE, VALUE_EDGE};
use oi_core::items::types::TerminalOffer;
use oi_core::utils::format::{EMPTY_VALUE, format_float, format_money, format_signed_money};

/// Below 0 the Terminal charges more than the market.
fn edge(offer: &TerminalOffer, charge: Option<f64>, currency: &str) -> Option<f64> {
    // The Terminal charges dollars, so there is nothing to compare in another currency.
    let is_comparable = currency == CHARGE_CURRENCY;
    is_comparable.then_some(offer.price? - charge?)
}

fn meta(offer: &TerminalOffer) -> String {
    let parts = [
        offer.rarity_name.clone(),
        offer.wear_name.clone(),
        offer.wear.map(format_float),
    ];
    let parts = parts.into_iter().flatten().filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(SEPARATOR)
}

fn item(offer: &TerminalOffer, cx: &App) -> Div {
    let muted = colors(cx).muted_foreground;
    let (weapon, skin) = split_item_name(&offer.name);
    // "Doppler | Phase 2" is "Doppler" here.
    let skin = split_item_name(skin).0.unwrap_or(skin);
    let weapon = weapon.filter(|weapon| !weapon.is_empty()).map(|weapon| {
        spaced_truncated(weapon.to_uppercase(), WEAPON_TRACKING)
            .text_size(WEAPON_SIZE)
            .line_height(WEAPON_LINE)
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted)
    });
    let words = div()
        .min_w(px(0.0))
        .children(weapon)
        .child(
            paragraph(skin.to_owned(), None)
                .text_size(px(16.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(
            paragraph(meta(offer), None)
                .mt(px(4.0))
                .mono()
                .text_size(META_SIZE)
                .line_height(px(16.0))
                .text_color(muted),
        );
    div()
        .flex()
        .min_w(px(0.0))
        .items_center()
        .gap(px(16.0))
        .child(ItemThumb {
            url: offer.image_url.clone().map(Into::into),
            rarity: None,
            size: ThumbSize::Square(PICTURE_SIDE),
        })
        .child(words)
}

fn facts(offer: &TerminalOffer, currency: &str, cx: &App) -> Div {
    let colors = colors(cx);
    let charge = offer
        .purchase_cost
        .map(|cents| f64::from(cents) / CENTS_PER_UNIT);
    let money = |amount: Option<f64>, currency: &str| {
        let words = amount.map_or_else(
            || EMPTY_VALUE.to_owned(),
            |amount| format_money(amount, currency),
        );
        div().flex().h(FACT_LINE).child(text(words))
    };
    let edge = edge(offer, charge, currency).map(|edge| {
        let (arrow, tone) = if edge >= 0.0 {
            (icons::UP, colors.success)
        } else {
            (icons::DOWN, colors.destructive)
        };
        div()
            .flex()
            .h(FACT_LINE)
            .items_center()
            .gap(px(2.0))
            .text_color(tone)
            .child(icon(arrow, ARROW_SIZE, tone))
            .child(text(format_signed_money(edge, currency)))
    });
    let labels = [TERMINAL_PRICE, MARKET_VALUE]
        .into_iter()
        .chain(edge.is_some().then_some(VALUE_EDGE));
    let column = || div().flex().flex_col().gap(px(4.0));
    div()
        .flex()
        .flex_none()
        .gap(px(24.0))
        .child(
            column()
                .line_height(FACT_LINE)
                .text_color(colors.muted_foreground)
                .children(labels.map(text)),
        )
        .child(
            column()
                .items_end()
                .type_xs()
                .mono()
                .child(money(charge, CHARGE_CURRENCY))
                .child(money(offer.price, currency))
                .children(edge),
        )
}

/// The offer on the table: the item, what the Terminal charges and what it is worth.
pub fn offer_card(offer: &TerminalOffer, currency: &str, cx: &App) -> Div {
    let theme = cx.global::<Theme>();
    let rarity = offer.rarity_color.as_deref().map(|hex| {
        div()
            .absolute()
            .top(px(12.0))
            .bottom(px(12.0))
            .left_0()
            .w(px(2.0))
            .bg(theme.chart_color(Some(&safe_data_color(hex))))
    });
    div()
        .relative()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .rounded_md()
        .border_1()
        .border_color(theme.colors.control)
        .bg(theme.colors.card)
        .p(px(16.0))
        .children(rarity)
        .child(item(offer, cx))
        .child(facts(offer, currency, cx))
}
