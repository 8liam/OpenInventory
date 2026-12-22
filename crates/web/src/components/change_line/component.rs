use super::config::{
    DOWN_CLASS, ENTRY_CLASS, ICON_SIZE, ICON_STROKE, LABEL_CLASS, ROOT_CLASS, UP_CLASS,
};
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::dashboard::change::{DAY, MONTH, WEEK};
use oi_core::items::dashboard_types::ValueChange;
use oi_core::utils::format::format_signed_money;

/// Value movement over each known window: a sign, an icon and a period. Success green, never lime.
#[component]
pub fn ChangeLine(
    #[prop(into)] change: Signal<ValueChange>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    move || {
        let ValueChange { day, week, month } = change.get();
        let known: Vec<_> = [(DAY, day), (WEEK, week), (MONTH, month)]
            .into_iter()
            .filter_map(|(label, value)| Some((label, value?)))
            .map(|(label, value)| entry(label, value, &currency.read()))
            .collect();
        (!known.is_empty()).then(|| view! { <div class=ROOT_CLASS>{known}</div> })
    }
}

fn entry(label: &'static str, value: f64, currency: &str) -> impl IntoView + use<> {
    let (arrow, tone) = if value >= 0.0 {
        (&icons::CHEVRON_UP, UP_CLASS)
    } else {
        (&icons::CHEVRON_DOWN, DOWN_CLASS)
    };
    view! {
        <span class=cn!(ENTRY_CLASS, tone)>
            <Icon icon=arrow size=ICON_SIZE stroke_width=ICON_STROKE />
            {format_signed_money(value, currency)}
            <span class=LABEL_CLASS>{label}</span>
        </span>
    }
}
