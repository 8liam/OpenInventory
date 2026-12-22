use super::attachments::item_chips;
use super::config::{
    ACCOUNT_CLASS, COMPACT_LINE_CLASS, DETAIL_CLASS, IMAGE_SIZE, NOTE_LINE_CLASS, PATTERN_LABEL,
};
use super::terminal::terminal_lines;
use crate::components::account_name::AccountName;
use crate::components::highlight_disclosure::HighlightDisclosure;
use crate::components::item_highlights::ItemHighlights;
use crate::components::item_label::{ItemLabel, NameFit};
use crate::stores::float_threshold;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;

/// An item in a list: its label, and under the name where it is and what is on it.
///
/// Still missing: the link that activates a sealed Terminal, which comes with `terminal_activate`.
#[component]
pub fn ItemCell(
    item: Arc<ListedItem>,
    /// The holding account, as a line under the name; for narrow rows, where there is no Account
    /// column.
    #[prop(optional, into)]
    account: Option<String>,
    /// A muted line under the name, e.g. where the item is, its float and pattern; narrow rows put
    /// the pattern here, not on a line of its own.
    #[prop(optional, into)]
    detail: Option<String>,
    /// Narrow rows: chips don't fit, so the tier and a count open the full highlight list instead.
    #[prop(optional)]
    compact: bool,
    /// Fixed-height table rows pass what their height allows.
    #[prop(optional)]
    name_fit: NameFit,
    /// Currency for the value shown in a charm's tooltip; the value is left out without it.
    #[prop(optional, into)]
    currency: Option<String>,
) -> impl IntoView {
    let detail = detail.filter(|detail| !detail.is_empty()).map(|detail| {
        let title = detail.clone();
        view! {
            <p class=DETAIL_CLASS title=title>
                {detail}
            </p>
        }
    });
    let account = account
        .filter(|account| !account.is_empty())
        .map(|account| view! { <AccountName name=account class=ACCOUNT_CLASS /> });
    let pattern = item.pattern.filter(|_| !compact).map(|pattern| {
        view! { <p class=NOTE_LINE_CLASS>{format!("{PATTERN_LABEL} #{pattern}")}</p> }
    });
    let terminal = item.terminal;
    let terminal = terminal.map(|terminal| terminal_lines(&item, terminal));
    let chips = item_chips(&item, currency.as_deref());
    // Reasons and attachments share one line, so the row keeps its fixed height.
    let highlights = item.highlights(float_threshold());
    let highlighted = highlights.tier.is_some() || !highlights.reasons.is_empty();
    let line = match (compact, chips) {
        (true, None) if !highlighted => ().into_any(),
        (true, chips) => view! {
            <div class=COMPACT_LINE_CLASS>
                <HighlightDisclosure item=Arc::clone(&item) show_count=true />
                {chips}
            </div>
        }
        .into_any(),
        (false, Some(chips)) => {
            view! { <ItemHighlights item=Arc::clone(&item)>{chips}</ItemHighlights> }.into_any()
        }
        (false, None) => view! { <ItemHighlights item=Arc::clone(&item) /> }.into_any(),
    };
    view! {
        <ItemLabel
            name=item.name.clone()
            image_url=item.image_url.clone()
            rarity_color=item.rarity_color.clone()
            custom_name=item.custom_name.clone()
            size=IMAGE_SIZE
            name_fit=name_fit
            compact_on_narrow=compact
        >
            {detail}
            {account}
            {pattern}
            {terminal}
            {line}
        </ItemLabel>
    }
}
