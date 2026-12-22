use super::attachments::{charm_list, sticker_list};
use super::config::{
    BADGES_CLASS, CUSTOM_NAME_CLASS, FLOAT_HEADER_CLASS, FLOAT_META_CLASS, FLOAT_VALUE_CLASS,
    HERO_CLASS, HERO_IMAGE_CLASS, IDENTITY_CLASS, IMAGE_SIZE, INSPECT_LINK_CLASS, LINK_ICON_SIZE,
    PLACEHOLDER_CLASS, PLACEHOLDER_ICON_SIZE, RARITY_BAR_CLASS, RARITY_DOT_CLASS, ROOT_CLASS,
    SECTION_CLASS, label,
};
use super::facts::fact_list;
use crate::components::attachment_image::AttachmentImage;
use crate::components::button::{ButtonVariant, link_class};
use crate::components::chip::{Chip, ChipTone};
use crate::components::float_bar::FloatBar;
use crate::components::item_thumb::ItemThumbBackdrop;
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::items::float_bar::{float_range_span, on_scale, wear_band_for};
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::ItemView;
use oi_core::utils::format::format_float_exact;
use std::sync::Arc;

fn hero(item: &ItemView) -> impl IntoView + use<> {
    let bar = item.rarity_color.as_ref().map(|color| {
        let style = format!("background: {color}");
        view! { <span aria-hidden="true" class=RARITY_BAR_CLASS style=style></span> }
    });
    let picture = match item.image_url.clone() {
        Some(url) => {
            view! { <AttachmentImage src=url name="" size=IMAGE_SIZE class=HERO_IMAGE_CLASS /> }
                .into_any()
        }
        None => view! {
            <div class=PLACEHOLDER_CLASS>
                <Icon icon=&icons::IMAGE_OFF size=PLACEHOLDER_ICON_SIZE />
                <span>{label::NO_IMAGE}</span>
            </div>
        }
        .into_any(),
    };
    view! {
        <div class=HERO_CLASS>
            <ItemThumbBackdrop rarity_color=item.rarity_color.clone() />
            {bar}
            {picture}
        </div>
    }
}

fn identity(item: &ItemView, wear_name: Option<&str>) -> impl IntoView + use<> {
    let custom_name = item
        .custom_name
        .as_ref()
        .map(|name| view! { <p class=CUSTOM_NAME_CLASS>{format!("“{name}”")}</p> });
    let stat_trak = item
        .is_stat_trak
        .then(|| view! { <Chip tone=ChipTone::Warning>{label::STAT_TRAK}</Chip> });
    let souvenir = item
        .is_souvenir
        .then(|| view! { <Chip tone=ChipTone::Accent>{label::SOUVENIR}</Chip> });
    let wear = wear_name.map(str::to_owned);
    let wear = wear.map(|name| view! { <Chip>{name}</Chip> });
    let rarity = item.rarity_name.clone().map(|name| {
        let dot = item.rarity_color.as_ref().map(|color| {
            let style = format!("background-color: {color}");
            view! { <span aria-hidden="true" class=RARITY_DOT_CLASS style=style></span> }
        });
        view! { <Chip>{dot} {name}</Chip> }
    });
    view! {
        <div class=IDENTITY_CLASS>
            {custom_name}
            <div class=BADGES_CLASS>{stat_trak} {souvenir} {wear} {rarity}</div>
        </div>
    }
}

/// The exact float on its bar, with the seed, the paint kit and the skin's own range.
fn float_section(item: &ItemView, wear: f64, wear_name: Option<&str>) -> impl IntoView + use<> {
    let exact = format_float_exact(wear);
    let seed = item
        .paint_seed
        .map(|seed| format!("{} {seed}", label::PAINT_SEED));
    let index = item
        .paint_index
        .map(|index| format!("{} {index}", label::PAINT_INDEX));
    let meta: Vec<String> = seed.into_iter().chain(index).collect();
    let spoken = match wear_name {
        Some(name) => format!("{exact}, {name}"),
        None => exact.clone(),
    };
    let range = float_range_span(item.min_wear, item.max_wear).map(|_| {
        let bound = |wear: Option<f64>| format_float_exact(wear.unwrap_or_default());
        let (min, max) = (bound(item.min_wear), bound(item.max_wear));
        let text = format!("{} {min}{}{max}", label::SKIN_RANGE, label::RANGE_SEPARATOR);
        view! { <p class=FLOAT_META_CLASS>{text}</p> }
    });
    view! {
        <section class=SECTION_CLASS aria-label=label::FLOAT>
            <div class=FLOAT_HEADER_CLASS>
                <span class=FLOAT_VALUE_CLASS>{exact}</span>
                <span class=FLOAT_META_CLASS>{meta.join(label::META_SEPARATOR)}</span>
            </div>
            <FloatBar
                value=wear
                min_wear=item.min_wear
                max_wear=item.max_wear
                value_text=spoken
            />
            {range}
        </section>
    }
}

/// Everything the app knows about one skin: image, float bar, stickers, charms, price and
/// location.
#[component]
pub fn ItemInspectCard(
    item: Arc<ListedItem>,
    /// Currency for prices; they are left out without it.
    #[prop(optional, into)]
    currency: Option<String>,
    /// Epoch ms used to tell whether a trade lock is still running.
    now: i64,
) -> impl IntoView {
    let currency = currency.as_deref();
    let band = wear_band_for(item.wear);
    let wear_name = item.wear_name.as_deref();
    let wear_name = wear_name.or(band.map(|band| band.label));
    let link = item.inspect_link.clone().map(|href| {
        let class = format!(
            "{} {INSPECT_LINK_CLASS}",
            link_class(ButtonVariant::Secondary)
        );
        view! {
            <a href=href class=class>
                <Icon icon=&icons::EXTERNAL_LINK size=LINK_ICON_SIZE />
                {label::INSPECT_IN_GAME}
            </a>
        }
    });
    let wear = on_scale(item.wear);
    let float = wear.map(|wear| float_section(&item, wear, wear_name));
    let seed_only = item.paint_seed.filter(|_| wear.is_none()).map(|seed| {
        view! { <p class=FLOAT_META_CLASS>{format!("{} {seed}", label::PAINT_SEED)}</p> }
    });
    view! {
        <div class=ROOT_CLASS>
            {hero(&item)} {identity(&item, wear_name)} {link} {float} {seed_only}
            {sticker_list(&item.stickers, currency)} {charm_list(&item.charms, currency)}
            {fact_list(&item, currency, now)}
        </div>
    }
}
