use super::config::{
    ATTACHMENT, CHARMS, FLOAT, HERO_HEIGHT, INSPECT_IN_GAME, LINK_ICON, META_SEPARATOR, NO_IMAGE,
    PADDING, PAINT_INDEX, PAINT_SEED, PATTERN, PICTURE, PLACEHOLDER_ICON, RANGE_SEPARATOR,
    RARITY_BAR, RARITY_INSET, SKIN_RANGE, SLOT_WIDTH, SOUVENIR, STAT_TRAK, STICKERS,
};
use super::facts::facts;
use crate::assets::icons;
use crate::components::attachment_image::AttachmentImage;
use crate::components::button::small_button;
use crate::components::chip::{Chip, ChipTone};
use crate::components::float_bar::float_bar;
use crate::components::icon::icon;
use crate::components::item_thumb::backdrop;
use crate::components::spaced_text::kicker;
use crate::components::text::{paragraph, text};
use crate::platform::open_link;
use crate::theme::{Theme, TypeScale, colors};
use gpui::{App, Div, Pixels, Role, SharedString, Stateful, div, prelude::*, px};
use oi_core::items::float_bar::{float_range_span, on_scale, wear_band_for};
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::{CharmView, StickerView};
use oi_core::utils::format::{format_float_exact, format_money};

/// The item's picture, float, stickers, charms and facts. `width` is what the card has inside its
/// padding.
pub fn inspect_card(item: &ListedItem, currency: &str, now: i64, width: Pixels, cx: &App) -> Div {
    let wear_name = item
        .wear_name
        .clone()
        .or_else(|| wear_band_for(item.wear).map(|band| band.label.to_owned()));
    let link = item.inspect_link.as_ref();
    let seed_alone = item.paint_seed.filter(|_| on_scale(item.wear).is_none());
    let stickers = item.stickers.iter().enumerate();
    let stickers = stickers.map(|(index, one)| sticker_line(index, one, currency, cx));
    let charms = item.charms.iter().enumerate();
    let charms = charms.map(|(index, one)| charm_line(index, one, currency, cx));
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .p(PADDING)
        .child(hero(item, width, cx))
        .child(identity(item, wear_name.clone(), cx))
        .children(link.map(|link| inspect_link(link.clone().into(), cx)))
        .children(float_section(item, wear_name.as_deref(), cx))
        .children(seed_alone.map(|seed| meta(format!("{PAINT_SEED} {seed}"), cx)))
        .children(attachments(STICKERS, stickers, cx))
        .children(attachments(CHARMS, charms, cx))
        .child(facts(item, currency, now, cx))
}

fn hero(item: &ListedItem, width: Pixels, cx: &App) -> Div {
    let theme = cx.global::<Theme>();
    let tint = theme.thumb_colors(item.rarity_color.as_deref());
    let picture = match &item.image_url {
        Some(url) => AttachmentImage {
            url: url.clone().into(),
            // The dialog says it already.
            name: SharedString::default(),
            side: PICTURE,
        }
        .into_any_element(),
        None => div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .rounded_sm()
            .bg(theme.colors.card)
            .px(px(8.0))
            .py(px(4.0))
            .type_xs()
            .child(icon(
                icons::IMAGE_OFF,
                PLACEHOLDER_ICON,
                theme.colors.foreground,
            ))
            .child(text(NO_IMAGE))
            .into_any_element(),
    };
    let rarity = tint.rarity.map(|rarity| {
        div()
            .absolute()
            .left_0()
            .top(RARITY_INSET)
            .bottom(RARITY_INSET)
            .w(RARITY_BAR)
            .bg(rarity)
    });
    div()
        .relative()
        .flex()
        .flex_none()
        .h(HERO_HEIGHT)
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded_md()
        .border_1()
        .border_color(theme.colors.border)
        .bg(tint.base)
        .child(backdrop(tint, f32::from(width), f32::from(HERO_HEIGHT)))
        .children(rarity)
        .child(picture)
}

fn identity(item: &ListedItem, wear_name: Option<String>, cx: &App) -> Div {
    let custom_name = item.custom_name.as_ref().map(|name| {
        paragraph(format!("\u{201c}{name}\u{201d}"), None)
            .type_sm()
            .text_color(colors(cx).muted_foreground)
    });
    let stat_trak = Chip::new("stat-trak", STAT_TRAK).tone(ChipTone::Warning);
    let souvenir = Chip::new("souvenir", SOUVENIR).tone(ChipTone::Accent);
    let rarity = item.rarity_name.as_ref().map(|name| {
        let theme = cx.global::<Theme>();
        let color = theme.thumb_colors(item.rarity_color.as_deref()).rarity;
        let chip = Chip::new("rarity", name.clone());
        match color {
            Some(color) => chip.dot(color),
            None => chip,
        }
    });
    let badges = [
        item.is_stat_trak.then_some(stat_trak),
        item.is_souvenir.then_some(souvenir),
        wear_name.map(|name| Chip::new("wear", name)),
        rarity,
    ];
    let badges = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .children(badges.into_iter().flatten());
    div()
        .flex()
        .flex_col()
        .min_w(px(0.0))
        .gap(px(8.0))
        .children(custom_name)
        .child(badges)
}

fn inspect_link(link: SharedString, cx: &App) -> Div {
    let arrow = icon(icons::EXTERNAL_LINK, LINK_ICON, colors(cx).foreground);
    let button = small_button("inspect-in-game", INSPECT_IN_GAME, false, cx)
        .role(Role::Link)
        .child(arrow)
        .child(text(INSPECT_IN_GAME))
        .on_click(move |_, _, cx| open_link(&link, cx));
    div().flex().child(button)
}

fn meta(words: impl Into<SharedString>, cx: &App) -> Div {
    paragraph(words, None)
        .type_xs()
        .tabular()
        .text_color(colors(cx).muted_foreground)
}

fn float_section(item: &ListedItem, wear_name: Option<&str>, cx: &App) -> Option<Stateful<Div>> {
    let wear = on_scale(item.wear)?;
    let exact = format_float_exact(wear);
    let named = |label: &str, value: u32| format!("{label} {value}");
    let numbers = [
        item.paint_seed.map(|seed| named(PAINT_SEED, seed)),
        item.paint_index.map(|index| named(PAINT_INDEX, index)),
    ];
    let numbers: Vec<_> = numbers.into_iter().flatten().collect();
    let numbers = (!numbers.is_empty()).then(|| meta(numbers.join(META_SEPARATOR), cx));
    let value_text = match wear_name {
        Some(name) => format!("{exact}, {name}"),
        None => exact.clone(),
    };
    let range = float_range_span(item.min_wear, item.max_wear).map(|_| {
        let [least, most] =
            [item.min_wear, item.max_wear].map(|bound| format_float_exact(bound.unwrap_or(0.0)));
        meta(format!("{SKIN_RANGE} {least}{RANGE_SEPARATOR}{most}"), cx)
    });
    Some(
        div()
            .id("float-section")
            .role(Role::Region)
            .aria_label(FLOAT)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .justify_between()
                    .gap_x(px(12.0))
                    .gap_y(px(2.0))
                    .child(
                        text(exact)
                            .figure()
                            .text_size(px(32.0))
                            .line_height(px(32.0)),
                    )
                    .children(numbers),
            )
            .child(float_bar(
                wear,
                (item.min_wear, item.max_wear),
                value_text,
                cx,
            ))
            .children(range),
    )
}

/// A titled list of what is on the item. `None` when there is nothing.
fn attachments(
    title: &'static str,
    lines: impl ExactSizeIterator<Item = Stateful<Div>>,
    cx: &App,
) -> Option<Stateful<Div>> {
    if lines.len() == 0 {
        return None;
    }
    let list = div()
        .id("list")
        .role(Role::List)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .children(lines);
    Some(
        div()
            .id(title)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(kicker(title, colors(cx).muted_foreground))
            .child(list),
    )
}

/// A line about something on the item. `slot` is which of the weapon's places it is on.
fn attachment(
    index: usize,
    slot: Option<usize>,
    picture: Option<&String>,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    let picture = match picture {
        Some(url) => AttachmentImage {
            url: url.clone().into(),
            // The line has the name.
            name: SharedString::default(),
            side: ATTACHMENT,
        }
        .into_any_element(),
        None => div()
            .flex_none()
            .size(px(ATTACHMENT))
            .rounded(px(4.0))
            .bg(colors.muted)
            .into_any_element(),
    };
    let slot = slot.map(|slot| {
        div()
            .flex_none()
            .w(SLOT_WIDTH)
            .text_center()
            .type_xs()
            .tabular()
            .text_color(colors.muted_foreground)
            .child(slot.to_string())
    });
    div()
        .id(index)
        .role(Role::ListItem)
        .flex()
        .min_w(px(0.0))
        .items_center()
        .gap(px(12.0))
        .border_b_1()
        .border_color(colors.border)
        .py(px(8.0))
        .children(slot)
        .child(picture)
}

fn name(name: &str) -> Div {
    let name = paragraph(name.to_owned(), None);
    let name = name.text_size(px(14.0)).line_height(px(19.0));
    div().flex().flex_1().flex_col().min_w(px(0.0)).child(name)
}

fn price(price: Option<f64>, currency: &str) -> Option<Div> {
    let price = text(format_money(price?, currency));
    Some(price.flex_none().type_xs().mono().tabular())
}

fn sticker_line(index: usize, one: &StickerView, currency: &str, cx: &App) -> Stateful<Div> {
    attachment(index, Some(index + 1), one.image_url.as_ref(), cx)
        .child(name(&one.name))
        .children(price(one.price, currency))
}

fn charm_line(index: usize, one: &CharmView, currency: &str, cx: &App) -> Stateful<Div> {
    let pattern = one
        .pattern
        .map(|pattern| meta(format!("{PATTERN} #{pattern}"), cx));
    attachment(index, None, one.image_url.as_ref(), cx)
        .child(name(&one.name).children(pattern))
        .children(price(one.price, currency))
}
