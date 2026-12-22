use super::config::{
    CHANGE_CLASS, CHART_CLASS, EMPTY_CLASS, FIGURE_CLASS, INTRO_CLASS, KICKER_CLASS,
    MIN_HISTORY_POINTS, ROOT_CLASS, STAT_CLASS, STAT_DETAIL_CLASS, STAT_LABEL_CLASS,
    STAT_VALUE_CLASS, STATS_CLASS, TOP_CLASS,
};
use crate::components::change_line::ChangeLine;
use crate::components::history_panel::HistoryPanel;
use crate::components::money_figure::MoneyFigure;
use leptos::prelude::*;
use oi_core::copy::dashboard::{
    CHARMS, CHARMS_DETAIL, HISTORY_EMPTY, INVENTORY, ITEMS, STORAGE, TOTAL_VALUE,
};
use oi_core::items::dashboard_types::{Dashboard, DashboardTotals};
use oi_core::utils::format::{format_integer, format_money};
use std::sync::Arc;

fn stat(label: &'static str, value: String, detail: Option<String>) -> impl IntoView {
    view! {
        <div class=STAT_CLASS>
            <dt class=STAT_LABEL_CLASS>{label}</dt>
            <dd class=STAT_VALUE_CLASS>
                {value}
                {detail.map(|detail| view! { <span class=STAT_DETAIL_CLASS>{detail}</span> })}
            </dd>
        </div>
    }
}

/// How the total splits; charms are listed only when they are worth something.
fn stats(totals: &DashboardTotals, currency: &str) -> impl IntoView + use<> {
    let money = |amount| format_money(amount, currency);
    let units = format!("{}/{} units", totals.units_loaded, totals.units_total);
    let charms = totals.charms_value;
    let charms =
        (charms > 0.0).then(|| stat(CHARMS, money(charms), Some(CHARMS_DETAIL.to_owned())));
    view! {
        {stat(INVENTORY, money(totals.inventory_value), None)}
        {stat(STORAGE, money(totals.storage_value), Some(units))}
        {stat(ITEMS, format_integer(totals.item_count.into()), None)}
        {charms}
    }
}

/// The page's focal point: total value as a ledger figure, its movement, the split, and the history
/// line.
#[component]
pub fn PortfolioHero(
    #[prop(into)] dashboard: Signal<Arc<Dashboard>>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    let totals = Memo::new(move |_| dashboard.read().totals);
    let change = Memo::new(move |_| dashboard.read().change);
    let history = Memo::new(move |_| dashboard.read().history.clone());
    let amount = Signal::derive(move || totals.get().value);
    let charted = Memo::new(move |_| history.read().len() >= MIN_HISTORY_POINTS);
    let chart = move || {
        if charted.get() {
            view! { <HistoryPanel history=history currency=currency /> }.into_any()
        } else {
            view! { <p class=EMPTY_CLASS>{HISTORY_EMPTY}</p> }.into_any()
        }
    };
    view! {
        <section class=ROOT_CLASS>
            // Sized by the section, not the viewport: the sidebar narrows it at tablet widths.
            <div class=TOP_CLASS>
                <div class=INTRO_CLASS>
                    <p class=KICKER_CLASS>{TOTAL_VALUE}</p>
                    <p class=FIGURE_CLASS>
                        <MoneyFigure amount=amount currency=currency />
                    </p>
                    <div class=CHANGE_CLASS>
                        <ChangeLine change=change currency=currency />
                    </div>
                </div>
                <dl class=STATS_CLASS>{move || stats(&totals.read(), &currency.read())}</dl>
            </div>
            <div class=CHART_CLASS>{chart}</div>
        </section>
    }
}
