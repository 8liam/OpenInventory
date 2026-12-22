use super::config::{
    ATTACHMENT_CLASS, CHARM_PREFIX, CHARMS, CLOSE, CLOSE_CLASS, CLOSE_ICON_SIZE, DETAILS_CLASS,
    FLOAT, FLOAT_DIGITS, HEAD_CLASS, ICON_SIZE, NUMBER_CLASS, REASON_CLASS, REASON_ICON_CLASS,
    REASONS_CLASS, REASONS_HEADING, REASONS_HEADING_CLASS, SEED, STICKER_PREFIX, STICKERS,
    TERM_CLASS, TIER_CLASS, TITLE_BLOCK_CLASS, TITLE_CLASS,
};
use crate::components::item_highlights::kind_icon;
use crate::dom::Id;
use crate::icons::{self, Icon};
use crate::stores::float_threshold;
use js_sys::Number;
use leptos::prelude::*;
use oi_core::copy::items as copy;
use oi_core::items::highlights_types::HighlightReason;
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;

/// `wear.toFixed(9)`.
fn exact_float(wear: f64) -> String {
    let text = Number::from(wear).to_fixed(FLOAT_DIGITS);
    text.map(String::from).unwrap_or_default()
}

fn attachment_list(label: &'static str, names: Vec<String>) -> Option<impl IntoView> {
    if names.is_empty() {
        return None;
    }
    let names = names.into_iter().map(|name| view! { <li>{name}</li> });
    Some(view! {
        <div class=ATTACHMENT_CLASS>
            <dt class=TERM_CLASS>{label}</dt>
            <dd>
                <ul>{names.collect_view()}</ul>
            </dd>
        </div>
    })
}

/// What is inside the open panel: the item's name and tier, every highlight reason, and its seed,
/// exact float and attachments.
#[component]
pub fn PanelContent(
    item: Arc<ListedItem>,
    title_id: Id,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let highlights = item.highlights(float_threshold());
    let tier = highlights
        .tier
        .as_ref()
        .map(|tier| view! { <p class=TIER_CLASS>{copy::tier_rank(tier.into())}</p> });
    let reason = |reason: &HighlightReason| {
        view! {
            <li class=REASON_CLASS>
                <Icon icon=kind_icon(reason.kind) size=ICON_SIZE class=REASON_ICON_CLASS />
                {reason.label.clone()}
            </li>
        }
    };
    let reasons = (!highlights.reasons.is_empty()).then(|| {
        view! {
            <div>
                <h3 class=REASONS_HEADING_CLASS>{REASONS_HEADING}</h3>
                <ul class=REASONS_CLASS>
                    {highlights.reasons.iter().map(reason).collect_view()}
                </ul>
            </div>
        }
    });
    let number = |label: &'static str, value: String| {
        view! {
            <dt class=TERM_CLASS>{label}</dt>
            <dd class=NUMBER_CLASS>{value}</dd>
        }
    };
    let stickers = item.stickers.iter();
    let stickers = stickers.map(|sticker| sticker.name.replacen(STICKER_PREFIX, "", 1));
    let charms = item.charms.iter();
    let charms = charms.map(|charm| charm.name.replacen(CHARM_PREFIX, "", 1));
    view! {
        <div class=HEAD_CLASS>
            <div class=TITLE_BLOCK_CLASS>
                <h2 id=title_id class=TITLE_CLASS>
                    {item.name.clone()}
                </h2>
                {tier}
            </div>
            <button
                type="button"
                aria-label=CLOSE
                class=CLOSE_CLASS
                on:click=move |_| on_close.run(())
            >
                <Icon icon=&icons::X size=CLOSE_ICON_SIZE />
            </button>
        </div>
        {reasons}
        <dl class=DETAILS_CLASS>
            {item.paint_seed.map(|seed| number(SEED, format!("#{seed}")))}
            {item.wear.map(|wear| number(FLOAT, exact_float(wear)))}
            {attachment_list(STICKERS, stickers.collect())}
            {attachment_list(CHARMS, charms.collect())}
        </dl>
    }
}
