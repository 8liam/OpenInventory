use super::config::{
    CHIP_VISIBILITY, FOLDED_CLASS, LABEL_SEPARATOR, LINE_CLASS, MORE_CLASS, MORE_VISIBILITY,
    TIER_CLASS, TIER_ICON, TIER_ICON_SIZE, TIER_PREFIX, WRAP_LINE_CLASS, kind_icon, tier_style,
};
use crate::components::chip::Chip;
use crate::icons::Icon;
use crate::stores::float_threshold;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::items as copy;
use oi_core::items::highlights_types::HighlightReason;
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;

/// How many reason chips show before the rest fold into `+N`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HighlightChips {
    /// As many as fit the width of the line.
    #[default]
    Fit,
    /// This many at every width.
    Count(usize),
    /// All of them, wrapped onto further lines.
    Wrap,
}

impl HighlightChips {
    fn chip_class(self, index: usize) -> &'static str {
        match self {
            Self::Wrap => "",
            Self::Fit => CHIP_VISIBILITY.get(index).unwrap_or(&FOLDED_CLASS),
            Self::Count(visible) if index < visible => "",
            Self::Count(_) => FOLDED_CLASS,
        }
    }
}

/// The `+N` chip for the reasons from `from` on, which it names for screen readers.
fn more_chip(
    reasons: &[HighlightReason],
    from: usize,
    class: &str,
) -> Option<impl IntoView + use<>> {
    let hidden = reasons.get(from..).filter(|hidden| !hidden.is_empty())?;
    let labels: Vec<&str> = hidden.iter().map(|reason| reason.label.as_str()).collect();
    let labels = labels.join(LABEL_SEPARATOR);
    let count = copy::more_highlights(hidden.len());
    Some(view! {
        <Chip class=cn!(MORE_CLASS, class) title=labels.clone()>
            <span aria-hidden="true">{count}</span>
            <span class="sr-only">{labels}</span>
        </Chip>
    })
}

/// Reason chips on one line under the item name, so a row never grows past its fixed height.
/// Chips that don't fit collapse into `+N`.
#[component]
pub fn ItemHighlights(
    item: Arc<ListedItem>,
    #[prop(optional)] chips: HighlightChips,
    /// Extra inline content kept on the same line, such as sticker thumbnails.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let reasons = &item.highlights(float_threshold()).reasons;
    if reasons.is_empty() && children.is_none() {
        return None;
    }
    let wrap = chips == HighlightChips::Wrap;
    let chip = |(index, reason): (usize, &HighlightReason)| {
        let class = cn!(
            (!wrap && index > 0).then_some("shrink-0"),
            chips.chip_class(index),
        );
        let label = reason.label.clone();
        view! {
            <Chip icon=kind_icon(reason.kind) class=class>
                {label}
            </Chip>
        }
    };
    let more = match chips {
        HighlightChips::Wrap => Vec::new(),
        HighlightChips::Count(visible) => vec![more_chip(reasons, visible, "")],
        HighlightChips::Fit => (1..)
            .zip(MORE_VISIBILITY)
            .map(|(from, class)| more_chip(reasons, from, class))
            .collect(),
    };
    let chips = reasons.iter().enumerate().map(chip).collect_view();
    Some(view! {
        <div class=if wrap { WRAP_LINE_CLASS } else { LINE_CLASS }>
            {chips} {more}
            {children.map(|children| children())}
        </div>
    })
}

/// Gem icon and "T1".."TX"; the most valuable tier is accented and lower tiers fade.
#[component]
pub fn ItemTierBadge(
    item: Arc<ListedItem>,
    #[prop(optional, into)] class: MaybeProp<String>,
    /// Inside a control that already names the tier, so the badge is visual only.
    #[prop(optional)]
    decorative: bool,
) -> impl IntoView {
    let tier = item.highlights(float_threshold()).tier.as_ref()?;
    let description = (!decorative).then(|| copy::tier_description(tier.into()));
    let number = tier.tier;
    Some(view! {
        <span
            role=(!decorative).then_some("img")
            aria-label=description.clone()
            aria-hidden=decorative.then_some("true")
            title=description
            class=move || cn!(TIER_CLASS, tier_style(number), class.get())
        >
            <Icon icon=TIER_ICON size=TIER_ICON_SIZE />
            {TIER_PREFIX}
            {number}
        </span>
    })
}
