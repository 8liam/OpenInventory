use super::config::{
    ATTACHMENTS_CLASS, CHARM_CLASS, CHARM_SIZE, CHIPS_CLASS, MAX_STICKERS, PLAYER_CLASS,
    STICKER_SIZE,
};
use crate::components::attachment_image::AttachmentImage;
use crate::components::highlight_player::HighlightPlayer;
use crate::components::item_note_chip::ItemNoteChip;
use crate::components::tooltip::Tooltip;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use oi_core::items::tooltips::{charm_tooltip_detail, sticker_tooltip_detail};
use oi_core::items::types::{CharmView, ItemView, StickerView};
use wasm_bindgen::JsCast;
use web_sys::HtmlDialogElement;

/// Keeps the player's clicks from selecting the row. The backdrop click is also cancelled, because
/// a surrounding label would otherwise toggle its checkbox.
fn isolate_click(event: MouseEvent) {
    event.stop_propagation();
    let target = event.target();
    if target.is_some_and(|target| target.is_instance_of::<HtmlDialogElement>()) {
        event.prevent_default();
    }
}

fn player(video_url: &str, title: &str) -> impl IntoView + use<> {
    let (video_url, title) = (video_url.to_owned(), title.to_owned());
    view! {
        <span class=PLAYER_CLASS on:click=isolate_click>
            <HighlightPlayer video_url=video_url title=title />
        </span>
    }
}

fn sticker_icon(sticker: &StickerView, currency: Option<&str>) -> Option<impl IntoView + use<>> {
    let url = sticker.image_url.clone()?;
    let name = sticker.name.clone();
    Some(view! {
        <Tooltip
            name=name.clone()
            image_url=url.clone()
            detail=sticker_tooltip_detail(sticker.price, currency)
        >
            <AttachmentImage src=url name=name size=STICKER_SIZE />
        </Tooltip>
    })
}

fn charm_icon(charm: &CharmView, currency: Option<&str>) -> impl IntoView + use<> {
    let name = charm.name.clone();
    let video = charm.video_url.as_ref();
    let video = video.map(|video| player(video, &charm.name));
    let pattern = charm.pattern;
    let picture = charm.image_url.clone();
    view! {
        <span class=CHARM_CLASS>
            <Tooltip
                name=name.clone()
                image_url=picture.clone()
                detail=charm_tooltip_detail(charm, currency)
            >
                {picture.map(|url| view! { <AttachmentImage src=url name=name size=CHARM_SIZE /> })}
                {pattern.map(|pattern| view! { <span>{format!("#{pattern}")}</span> })}
            </Tooltip>
            {video}
        </span>
    }
}

/// The item's highlight reel, note, stickers and charms on one line, or `None` without any.
pub fn item_chips(item: &ItemView, currency: Option<&str>) -> Option<impl IntoView + use<>> {
    // A sticker without an image would render as a broken-image glyph; its name is in the item
    // data.
    let stickers = item.stickers.iter();
    let stickers: Vec<_> = stickers
        .filter_map(|sticker| sticker_icon(sticker, currency))
        .take(MAX_STICKERS)
        .collect();
    let charms = item.charms.iter().map(|charm| charm_icon(charm, currency));
    let attachments = (!stickers.is_empty() || !item.charms.is_empty())
        .then(|| view! { <span class=ATTACHMENTS_CLASS>{stickers} {charms.collect_view()}</span> });
    let video = item.video_url.as_ref();
    let video = video.map(|video| player(video, &item.name));
    let note = item.note.clone();
    let note = note.map(|note| view! { <ItemNoteChip note=note /> });
    if video.is_none() && note.is_none() && attachments.is_none() {
        return None;
    }
    Some(view! { <div class=CHIPS_CLASS>{video} {note} {attachments}</div> })
}
