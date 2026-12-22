use super::config::ROOT_CLASS;
use crate::components::breakdown_panel::BreakdownPanelSkeleton;
use crate::components::holdings_table::HoldingsTableSkeleton;
use crate::components::insights::InsightsSkeleton;
use crate::components::loading_region::LoadingRegion;
use crate::components::panel::Panel;
use crate::components::portfolio_hero::PortfolioHeroSkeleton;
use leptos::prelude::*;
use oi_core::copy::dashboard::{HOLDINGS_TITLE, INSIGHTS_TITLE};
use oi_core::items::dashboard_page_config::BREAKDOWN_CLASS;
use oi_core::layout::page_config::{FIVE_COLUMNS, SPAN_THREE};

/// The whole dashboard body, laid out exactly like the loaded page.
#[component]
pub fn DashboardSkeleton() -> impl IntoView {
    view! {
        <LoadingRegion class=ROOT_CLASS>
            <PortfolioHeroSkeleton />
            <div class=FIVE_COLUMNS>
                <Panel title=HOLDINGS_TITLE class=SPAN_THREE>
                    <HoldingsTableSkeleton />
                </Panel>
                <BreakdownPanelSkeleton class=BREAKDOWN_CLASS />
            </div>
            <Panel title=INSIGHTS_TITLE>
                <InsightsSkeleton />
            </Panel>
        </LoadingRegion>
    }
}
