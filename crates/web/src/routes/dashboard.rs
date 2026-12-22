use crate::client::{
    RemoteStatus, use_refresh_accounts, use_remote_data, use_restore_focus_on_recovery,
    use_scoped_path, use_single_account_label, use_storage_snapshot,
};
use crate::components::breakdown_panel::BreakdownPanel;
use crate::components::button::Button;
use crate::components::dashboard_skeleton::DashboardSkeleton;
use crate::components::holdings_table::HoldingsTable;
use crate::components::insights::Insights;
use crate::components::load_error::LoadError;
use crate::components::panel::Panel;
use crate::components::portfolio_hero::PortfolioHero;
use crate::components::updated_header::UpdatedHeader;
use crate::icons::{self, Icon};
use crate::stores::SETTINGS;
use crate::view::while_some;
use leptos::prelude::*;
use oi_core::copy::common::{REFRESH, REFRESHING};
use oi_core::copy::dashboard::{
    HOLDINGS_TITLE, INSIGHTS_TITLE, TITLE, UNITS_LOADING, UNITS_PARTIAL,
};
use oi_core::copy::refresh::aria_for;
use oi_core::copy::settings::marketplaces;
use oi_core::items::dashboard_page_config::{BREAKDOWN_CLASS, REFRESH_ICON_SIZE, WARNING_CLASS};
use oi_core::items::dashboard_types::Dashboard;
use oi_core::layout::page_config::{
    ERROR_NOTE, FIVE_COLUMNS, NOTE, SCROLL_REGION, SPAN_THREE, SPINNING,
};
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api;
use std::sync::Arc;

/// The portfolio at a glance: what it is worth, how that moved, and where the value sits.
#[component]
pub fn DashboardPage() -> impl IntoView {
    let snapshot = use_storage_snapshot();
    let loading_units = Memo::new(move |_| snapshot.read().loading_units);
    let path = Signal::derive(|| {
        let query = SETTINGS.with(Settings::price_query);
        format!("{}?{query}", storage_api::DASHBOARD)
    });
    let revision = Signal::derive(move || snapshot.read().revision);
    let data = use_remote_data::<Dashboard>(use_scoped_path(path), revision);
    use_restore_focus_on_recovery(data.status());

    let currency =
        Signal::derive(|| SETTINGS.with(|settings| settings.currency.as_str().to_owned()));
    let source = Signal::derive(|| {
        SETTINGS.with(|settings| marketplaces::name(settings.marketplace).to_owned())
    });
    let updated_at = Signal::derive(move || data.ready().get()?.price_updated_at);

    let refresh = use_refresh_accounts();
    let refresh_label = move || aria_for(&refresh.scope_label.read());
    let cannot_refresh = Signal::derive(move || {
        refresh.busy.get() || loading_units.get() || !refresh.can_refresh.get()
    });
    let units_note = move || {
        loading_units
            .get()
            .then(|| view! { <span class=NOTE>{UNITS_LOADING} "…"</span> })
    };
    let refresh_error = move || {
        let error = refresh.error.get();
        error.map(|error| {
            view! {
                <p role="alert" class=ERROR_NOTE>
                    {error}
                </p>
            }
        })
    };
    let waiting = move || match data.status().get() {
        RemoteStatus::Loading => Some(view! { <DashboardSkeleton /> }.into_any()),
        RemoteStatus::Error => Some(
            view! {
                <LoadError
                    message=data.message()
                    on_retry=data.retry()
                    retrying=data.retrying()
                />
            }
            .into_any(),
        ),
        RemoteStatus::Ready => None,
    };
    view! {
        <UpdatedHeader
            title=TITLE
            price_updated_at=updated_at
            source=source
            account=use_single_account_label()
        >
            {units_note}
            <Button
                small=true
                attr:aria-label=refresh_label
                attr:title=refresh_label
                disabled=cannot_refresh
                on:click=move |_| refresh.refresh.run(())
            >
                <Icon
                    icon=&icons::REFRESH_CW
                    size=REFRESH_ICON_SIZE
                    class=move || if refresh.busy.get() { SPINNING } else { "" }
                />
                {move || if refresh.busy.get() { REFRESHING } else { REFRESH }}
            </Button>
        </UpdatedHeader>
        {refresh_error}
        {waiting}
        {while_some(data.ready(), move |dashboard| {
            view! { <DashboardBody dashboard=dashboard currency=currency /> }
        })}
    }
}

#[component]
fn DashboardBody(dashboard: Signal<Arc<Dashboard>>, currency: Signal<String>) -> impl IntoView {
    let units_missing = Memo::new(move |_| {
        let totals = dashboard.read().totals;
        totals.units_loaded < totals.units_total
    });
    let holdings = Memo::new(move |_| dashboard.read().top_holdings.clone());
    let insights = Memo::new(move |_| dashboard.read().insights.clone());
    let units_warning = move || {
        units_missing
            .get()
            .then(|| view! { <p class=WARNING_CLASS>{UNITS_PARTIAL}</p> })
    };
    view! {
        <div role="region" aria-label=TITLE tabindex="0" class=SCROLL_REGION>
            {units_warning}
            <PortfolioHero dashboard=dashboard currency=currency />
            <div class=FIVE_COLUMNS>
                <Panel title=HOLDINGS_TITLE class=SPAN_THREE>
                    <HoldingsTable holdings=holdings currency=currency />
                </Panel>
                <BreakdownPanel dashboard=dashboard currency=currency class=BREAKDOWN_CLASS />
            </div>
            <Panel title=INSIGHTS_TITLE>
                <Insights insights=insights currency=currency />
            </Panel>
        </div>
    }
}
