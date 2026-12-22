use super::config::{
    BAR_CLASS, CHART_CLASS, COLUMN_CLASS, COUNT_CLASS, DETAILS_CLASS, ENDS_CLASS, FULL_MONTH_MAX,
    HEIGHT, ITEM_CLASS, LABEL_RESERVE, LABELLED_MAX, LIST_CLASS, MAX_MONTHS, MIN_BAR, MONTH_CLASS,
    MONTH_SEPARATOR, SLIM_BAR_CLASS, SUMMARY, SUMMARY_CLASS, VALUE_CLASS,
};
use crate::dom::{number, percent, px};
use leptos::prelude::*;
use oi_core::cases::types::MonthCount;
use oi_core::utils::format::format_integer;

fn count_text(month: &MonthCount) -> String {
    format_integer(f64::from(month.count))
}

/// A bar with its count above and its month below.
fn labelled_bar(month: &MonthCount, share: f64, full_month: bool) -> AnyView {
    let height = if month.count == 0 {
        px(0.0)
    } else {
        let share = number(share);
        format!("max({MIN_BAR}, calc((100% - {LABEL_RESERVE}) * {share}))")
    };
    let number_only = month.month.split(MONTH_SEPARATOR).nth(1);
    let label = number_only.filter(|_| !full_month).unwrap_or(&month.month);
    view! {
        <div class=COLUMN_CLASS>
            <span class=VALUE_CLASS>{count_text(month)}</span>
            <div class=BAR_CLASS style:height=height></div>
            <span class=MONTH_CLASS>{label.to_owned()}</span>
        </div>
    }
    .into_any()
}

/// One bar per month, with an expandable count list for touch and keyboard users. Up to a dozen
/// months each bar shows its count and month (in full while there are few) and stays narrow; with
/// more, only the first and last month are labelled.
#[component]
pub fn MonthlyBars(#[prop(into)] months: Signal<Vec<MonthCount>>) -> impl IntoView {
    let shown = Memo::new(move |_| {
        let months = months.read();
        months[months.len().saturating_sub(MAX_MONTHS)..].to_vec()
    });
    let bars = move || {
        let shown = shown.read();
        let max = shown.iter().map(|month| month.count).max().unwrap_or(0);
        let share = |month: &MonthCount| f64::from(month.count) / f64::from(max.max(1));
        let bar = |month: &MonthCount| {
            if shown.len() <= LABELLED_MAX {
                labelled_bar(month, share(month), shown.len() <= FULL_MONTH_MAX)
            } else {
                let height = percent(share(month) * 100.0);
                view! { <div class=SLIM_BAR_CLASS style:height=height></div> }.into_any()
            }
        };
        shown.iter().map(bar).collect_view()
    };
    let ends = move || {
        let shown = shown.read();
        (shown.len() > FULL_MONTH_MAX).then(|| {
            let name = |month: Option<&MonthCount>| month.map(|month| month.month.clone());
            view! {
                <div class=ENDS_CLASS>
                    <span>{name(shown.first())}</span>
                    <span>{name(shown.last())}</span>
                </div>
            }
        })
    };
    let counts = move || {
        let shown = shown.read();
        let row = |month: &MonthCount| {
            view! {
                <div class=ITEM_CLASS>
                    <dt>{month.month.clone()}</dt>
                    <dd class=COUNT_CLASS>{count_text(month)}</dd>
                </div>
            }
        };
        shown.iter().map(row).collect_view()
    };
    view! {
        <div>
            <div class=CHART_CLASS style:height=px(HEIGHT) aria-hidden="true">
                {bars}
            </div>
            {ends}
            <details class=DETAILS_CLASS>
                <summary class=SUMMARY_CLASS>{SUMMARY}</summary>
                <dl class=LIST_CLASS>{counts}</dl>
            </details>
        </div>
    }
}
