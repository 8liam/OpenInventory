use super::config::{
    ATTACHMENT_CLASS, ATTACHMENT_IMAGE_CLASS, ATTACHMENT_META_CLASS, ATTACHMENT_NAME_CLASS,
    ATTACHMENT_PLACEHOLDER_CLASS, ATTACHMENT_PRICE_CLASS, ATTACHMENT_SIZE, ATTACHMENT_TEXT_CLASS,
    LIST_CLASS, SECTION_CLASS, SECTION_TITLE_CLASS, SLOT_CLASS, label,
};
use crate::components::attachment_image::AttachmentImage;
use leptos::prelude::*;
use oi_core::items::types::{CharmView, StickerView};
use oi_core::utils::format::format_money;

fn picture(url: Option<&String>) -> AnyView {
    match url {
        Some(url) => view! {
            <AttachmentImage
                src=url.clone()
                name=""
                size=ATTACHMENT_SIZE
                class=ATTACHMENT_IMAGE_CLASS
            />
        }
        .into_any(),
        None => {
            view! { <span aria-hidden="true" class=ATTACHMENT_PLACEHOLDER_CLASS></span> }.into_any()
        }
    }
}

fn price_tag(price: Option<f64>, currency: Option<&str>) -> Option<impl IntoView + use<>> {
    let text = format_money(price?, currency?);
    Some(view! { <span class=ATTACHMENT_PRICE_CLASS>{text}</span> })
}

/// The stickers by slot, with their prices.
pub fn sticker_list(
    stickers: &[StickerView],
    currency: Option<&str>,
) -> Option<impl IntoView + use<>> {
    if stickers.is_empty() {
        return None;
    }
    let row = |(slot, sticker): (usize, &StickerView)| {
        view! {
            <li class=ATTACHMENT_CLASS>
                <span aria-hidden="true" class=SLOT_CLASS>
                    {slot}
                </span>
                {picture(sticker.image_url.as_ref())}
                <span class=ATTACHMENT_TEXT_CLASS>
                    <span class=ATTACHMENT_NAME_CLASS>{sticker.name.clone()}</span>
                </span>
                {price_tag(sticker.price, currency)}
            </li>
        }
    };
    Some(view! {
        <section class=SECTION_CLASS>
            <h3 class=SECTION_TITLE_CLASS>{label::STICKERS}</h3>
            <ol class=LIST_CLASS>{(1..).zip(stickers).map(row).collect_view()}</ol>
        </section>
    })
}

/// The charms, with their pattern and price.
pub fn charm_list(charms: &[CharmView], currency: Option<&str>) -> Option<impl IntoView + use<>> {
    if charms.is_empty() {
        return None;
    }
    let row = |charm: &CharmView| {
        let pattern = charm.pattern.map(|pattern| {
            let text = format!("{} #{pattern}", label::PATTERN);
            view! { <span class=ATTACHMENT_META_CLASS>{text}</span> }
        });
        view! {
            <li class=ATTACHMENT_CLASS>
                {picture(charm.image_url.as_ref())}
                <span class=ATTACHMENT_TEXT_CLASS>
                    <span class=ATTACHMENT_NAME_CLASS>{charm.name.clone()}</span>
                    {pattern}
                </span>
                {price_tag(charm.price, currency)}
            </li>
        }
    };
    Some(view! {
        <section class=SECTION_CLASS>
            <h3 class=SECTION_TITLE_CLASS>{label::CHARMS}</h3>
            <ul class=LIST_CLASS>{charms.iter().map(row).collect_view()}</ul>
        </section>
    })
}
