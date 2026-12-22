//! What a card says under its picture.

use super::config::{
    ACCOUNT_CLASS, ATTACHMENT_IMAGE_CLASS, ATTACHMENT_SIZE, ATTACHMENTS_CLASS, CHARM_CLASS,
    CHIPS_CLASS, CUSTOM_NAME_CLASS, FIGURES_CLASS, FOOTER_CLASS, LOCATION_CLASS,
    LOCATION_NAME_CLASS, LOCATION_SEPARATOR, MAX_STICKERS, NAME_SEPARATOR, NUMBER_CLASS,
    PRICE_CLASS, SIDE_FIGURE_CLASS, SKIN_CLASS, TEXT_CLASS, WEAPON_CLASS, WEAR_CLASS,
};
use super::wear::split_wear;
use crate::components::account_name::AccountName;
use crate::components::attachment_image::AttachmentImage;
use crate::components::chip::Chip;
use crate::components::chip_row::ChipRow;
use crate::components::highlight_player::HighlightPlayer;
use crate::components::item_highlights::{HighlightChips, ItemHighlights};
use crate::components::item_label::split_item_name;
use crate::components::item_note_chip::ItemNoteChip;
use crate::components::tooltip::Tooltip;
use crate::view::shown;
use leptos::prelude::*;
use oi_core::copy::{common, item_columns, item_grid_card, items, terminal};
use oi_core::items::attached_value::attached_charms_value;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::tooltips::{charm_tooltip_detail, sticker_tooltip_detail};
use oi_core::items::types::{CharmView, ItemView, StickerView};
use oi_core::utils::format::{format_float, format_money};
use std::sync::Arc;

fn name_block(item: &ItemView) -> impl IntoView + use<> {
    let (weapon, full_skin) = split_item_name(&item.name);
    let (skin, wear) = split_wear(full_skin, item.wear_name.as_deref());
    let weapon = weapon.filter(|weapon| !weapon.is_empty());
    let weapon = weapon.map(|weapon| view! { <p class=WEAPON_CLASS>{weapon.to_owned()}</p> });
    let custom = item.custom_name.as_ref().filter(|name| !name.is_empty());
    let custom =
        custom.map(|name| view! { <span class=CUSTOM_NAME_CLASS>{format!(" “{name}”")}</span> });
    let wear = wear.map(|wear| view! { <p class=WEAR_CLASS>{wear.to_owned()}</p> });
    view! {
        <div class=TEXT_CLASS>
            {weapon}
            <p class=SKIN_CLASS title=item.name.clone()>
                {skin.to_owned()}
                {custom}
            </p>
            {wear}
        </div>
    }
}

/// The price, and beside it a Terminal's state or the item's float.
fn figures(item: &ItemView, currency: &str) -> impl IntoView + use<> {
    let price = item.price.map(|price| format_money(price, currency));
    let charms = attached_charms_value(item).map(|value| {
        view! {
            <p class=SIDE_FIGURE_CLASS title=item_grid_card::CHARMS_VALUE_TITLE>
                {item_grid_card::CHARMS_VALUE_PREFIX}
                {format_money(value, currency)}
            </p>
        }
    });
    let status = match item.terminal {
        Some(state) if state.is_active => Some(terminal::ACTIVE.to_owned()),
        Some(_) => Some(terminal::SEALED.to_owned()),
        None => item.wear.map(format_float),
    };
    let status_title = item.terminal.is_none().then_some(item_columns::FLOAT);
    let status = status.map(|status| {
        view! {
            <p class=SIDE_FIGURE_CLASS title=status_title>
                {status}
            </p>
        }
    });
    view! {
        <div class=FIGURES_CLASS>
            <p class=PRICE_CLASS>{price.unwrap_or_else(|| common::EMPTY.to_owned())}</p>
            {charms}
            {status}
        </div>
    }
}

fn attachment(src: &str, name: &str) -> impl IntoView + use<> {
    let (src, name) = (src.to_owned(), name.to_owned());
    view! {
        <AttachmentImage src=src name=name size=ATTACHMENT_SIZE class=ATTACHMENT_IMAGE_CLASS />
    }
}

fn sticker_icon(sticker: &StickerView, src: &str, currency: &str) -> impl IntoView + use<> {
    let picture = attachment(src, &sticker.name);
    view! {
        <Tooltip
            name=sticker.name.clone()
            image_url=src.to_owned()
            detail=sticker_tooltip_detail(sticker.price, Some(currency))
        >
            {picture}
        </Tooltip>
    }
}

fn charm_icon(charm: &CharmView, currency: &str) -> impl IntoView + use<> {
    let name = charm.name.clone();
    let picture = match &charm.image_url {
        Some(src) => attachment(src, &name).into_any(),
        None => {
            let name = name.clone();
            view! { <Chip>{name.clone()}</Chip> }.into_any()
        }
    };
    let pattern = charm
        .pattern
        .map(|pattern| view! { <span class=NUMBER_CLASS>{format!("#{pattern}")}</span> });
    view! {
        <span class=CHARM_CLASS>
            <Tooltip
                name=name
                image_url=charm.image_url.clone()
                detail=charm_tooltip_detail(charm, Some(currency))
            >
                {picture}
            </Tooltip>
            {pattern}
        </span>
    }
}

/// Stickers, the ones there is no room for as a count, and charms.
fn attachments(item: &ItemView, currency: &str) -> Option<impl IntoView + use<>> {
    // A sticker without an image would render as a broken-image glyph; its name is in the item
    // data.
    let pictured = item.stickers.iter();
    let pictured: Vec<(&StickerView, &str)> = pictured
        .filter_map(|sticker| Some((sticker, sticker.image_url.as_deref()?)))
        .collect();
    if pictured.is_empty() && item.charms.is_empty() {
        return None;
    }
    let icons = pictured.iter().take(MAX_STICKERS);
    let icons = icons.map(|(sticker, src)| sticker_icon(sticker, src, currency));
    let icons = icons.collect_view();
    let hidden = pictured.get(MAX_STICKERS..).unwrap_or_default();
    let hidden = (!hidden.is_empty()).then(|| {
        let names: Vec<&str> = hidden
            .iter()
            .map(|(sticker, _)| sticker.name.as_str())
            .collect();
        let count = items::more_highlights(hidden.len());
        view! {
            <Chip class=NUMBER_CLASS title=names.join(NAME_SEPARATOR)>
                {count}
            </Chip>
        }
    });
    let charms = item.charms.iter().map(|charm| charm_icon(charm, currency));
    let charms = charms.collect_view();
    Some(view! { <div class=ATTACHMENTS_CLASS>{icons} {hidden} {charms}</div> })
}

/// The charms' highlight reels and the item's own.
fn players(item: &ItemView) -> Option<impl IntoView + use<>> {
    let charms = item.charms.iter();
    let charms = charms.filter_map(|charm| Some((charm.video_url.clone()?, charm.name.clone())));
    let own = item.video_url.iter();
    let own = own.map(|video| (video.clone(), item.name.clone()));
    let reels: Vec<(String, String)> = charms.chain(own).collect();
    if reels.is_empty() {
        return None;
    }
    // The card toggles on click; the player's clicks are not for it.
    let player = |(video_url, title)| {
        view! {
            <span on:click=|event| event.stop_propagation()>
                <HighlightPlayer video_url=video_url title=title />
            </span>
        }
    };
    let reels = reels.into_iter().map(player).collect_view();
    Some(view! { <ChipRow class=CHIPS_CLASS>{reels}</ChipRow> })
}

fn location(item: &ItemView, account_name: MaybeProp<String>) -> impl IntoView + use<> {
    let account = move || {
        shown(account_name).map(|name| {
            view! {
                <AccountName name=name class=ACCOUNT_CLASS />
                <span aria-hidden="true">{LOCATION_SEPARATOR}</span>
            }
        })
    };
    view! {
        <p class=LOCATION_CLASS>
            {account} <span class=LOCATION_NAME_CLASS>{item.location_name.clone()}</span>
        </p>
    }
}

/// Name, price and highlights, with attachments, note and location pinned below.
pub fn card_details(
    item: &Arc<ListedItem>,
    currency: &str,
    show_location: bool,
    account_name: MaybeProp<String>,
) -> impl IntoView + use<> {
    let highlights = match item.note.clone() {
        Some(note) => view! {
            <ItemHighlights item=Arc::clone(item) chips=HighlightChips::Wrap>
                <ItemNoteChip note=note />
            </ItemHighlights>
        }
        .into_any(),
        None => {
            view! { <ItemHighlights item=Arc::clone(item) chips=HighlightChips::Wrap /> }.into_any()
        }
    };
    let attachments = attachments(item, currency);
    let players = players(item);
    let location = show_location.then(|| location(item, account_name));
    let has_footer = attachments.is_some() || players.is_some() || location.is_some();
    let footer = has_footer
        .then(|| view! { <div class=FOOTER_CLASS>{attachments} {players} {location}</div> });
    view! {
        {name_block(item)}
        {figures(item, currency)}
        {highlights}
        {footer}
    }
}
