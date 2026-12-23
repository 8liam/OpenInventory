use super::config::{
    CHARMS_VALUE, COLLECTIONS, LIST_SEPARATOR, LOCATION, NOTE, PRICE, STICKERS_VALUE, TRADE_LOCK,
};
use crate::components::item_attachments::on_one_line;
use crate::components::text::{paragraph, text};
use crate::platform::host;
use crate::theme::{TypeScale, colors, tabular_features};
use gpui::{App, Div, FontWeight, div, prelude::*, px};
use oi_core::items::attached_value::{applied_stickers_value, attached_charms_value};
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::{format_date_time, format_money};

/// What is known about the item, a line each.
pub fn facts(item: &ListedItem, currency: &str, now: i64, cx: &App) -> Div {
    let money = |value: f64| format_money(value, currency);
    let collections = (!item.collections.is_empty()).then(|| item.collections.join(LIST_SEPARATOR));
    let locked_until = item.tradable_after.filter(|until| *until > now);
    let locked_until =
        locked_until.map(|until| format_date_time(until, host(cx).utc_offset_minutes(until)));
    let facts = [
        (STICKERS_VALUE, applied_stickers_value(item).map(money)),
        (CHARMS_VALUE, attached_charms_value(item).map(money)),
        (COLLECTIONS, collections),
        (LOCATION, Some(item.location_name.clone())),
        (TRADE_LOCK, locked_until),
        (NOTE, item.note.as_deref().map(on_one_line)),
    ];
    let facts = facts.into_iter();
    let facts = facts.filter_map(|(label, value)| Some(fact(label, paragraph(value?, None), cx)));
    let price = item.price.map(|price| {
        let value = text(money(price)).mono();
        fact(PRICE, value.font_weight(FontWeight::SEMIBOLD), cx)
    });
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .type_sm()
        .children(price)
        .children(facts)
}

fn fact(label: &'static str, value: Div, cx: &App) -> Div {
    let label = text(label)
        .flex_none()
        .text_color(colors(cx).muted_foreground);
    let value = value
        .flex_1()
        .min_w(px(0.0))
        .text_right()
        .font_features(tabular_features());
    div().flex().gap(px(16.0)).child(label).child(value)
}
