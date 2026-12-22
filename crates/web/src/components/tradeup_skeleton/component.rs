use crate::components::item_cell;
use crate::components::loading_region::LoadingRegion;
use crate::components::metric::MetricSkeleton;
use crate::components::panel::Panel;
use crate::components::skeleton::Skeleton;
use leptos::prelude::*;
use oi_core::copy::tradeup as copy;
use oi_core::tradeup::config::INPUT_COUNT;

/// Trade-ups always take the same number of inputs; outcomes vary, so show a typical spread.
const OUTCOME_ROWS: u32 = 6;
const OUTCOME_THUMB_SIZE: u32 = 40;
const INPUT_PRICE_CLASS: &str = "h-4 w-14";
const OUTCOME_PRICE_CLASS: &str = "h-4 w-24";

/// The trade-up page body: real labels and panel titles, placeholders for every figure and row.
#[component]
pub fn TradeUpSkeleton() -> impl IntoView {
    view! {
        <LoadingRegion class="flex flex-col gap-4 [&>*]:shrink-0">
            <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
                <MetricSkeleton label=copy::INPUT_COST />
                <MetricSkeleton label=copy::AVERAGE_FLOAT />
                <MetricSkeleton label=copy::EXPECTED_VALUE />
                <MetricSkeleton label=copy::EXPECTED_RETURN />
            </div>
            <p class="text-xs text-muted-foreground">{copy::FORMULA_NOTE}</p>
            <div class="flex flex-col gap-3">
                <Panel title=copy::INPUTS>
                    <ul class="flex flex-col gap-2">
                        {rows(INPUT_COUNT, item_cell::IMAGE_SIZE, INPUT_PRICE_CLASS)}
                    </ul>
                </Panel>
                <Panel title=copy::OUTCOMES>
                    <ul class="flex flex-col gap-2">
                        {rows(OUTCOME_ROWS, OUTCOME_THUMB_SIZE, OUTCOME_PRICE_CLASS)}
                    </ul>
                </Panel>
            </div>
        </LoadingRegion>
    }
}

fn rows(count: u32, thumb: u32, price_class: &'static str) -> impl IntoView {
    let row = |_| {
        view! {
            <li class="flex items-center justify-between gap-3">
                <div class="flex min-w-0 items-center gap-3">
                    <Skeleton
                        class="shrink-0 rounded-md"
                        style=format!("width: {thumb}px; height: {thumb}px")
                    />
                    <div class="min-w-0">
                        <Skeleton class="mb-0.5 h-[11px] w-16" />
                        <Skeleton class="h-4 w-40" />
                    </div>
                </div>
                <Skeleton class=price_class />
            </li>
        }
    };
    (0..count).map(row).collect_view()
}
