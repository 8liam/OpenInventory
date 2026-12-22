use super::config::{GRID_CLASS, LIST_CLASS, ROW_CLASS, THUMB_SIZE, TITLE_CLASS};
use crate::components::skeleton::Skeleton;
use crate::dom::px;
use leptos::prelude::*;
use oi_core::copy::insights::{HIGHEST_FLOATS, LOWEST_FLOATS, STACKS};
use oi_core::storage::config::dashboard::HIGHLIGHT_COUNT;

fn row() -> impl IntoView {
    let side = px(THUMB_SIZE.into());
    view! {
        <li class=ROW_CLASS>
            <div class="flex min-w-0 items-center gap-3">
                <Skeleton
                    class="shrink-0 rounded-md"
                    style=format!("width: {side}; height: {side}")
                />
                <div class="min-w-0">
                    <Skeleton class="mb-0.5 h-[11px] w-14" />
                    <Skeleton class="h-4 w-28" />
                </div>
            </div>
            <Skeleton class="h-4 w-10" />
        </li>
    }
}

/// The three lists of `Insights`: real headings, placeholder rows.
#[component]
pub fn InsightsSkeleton() -> impl IntoView {
    let list = |title| {
        let rows = (0..HIGHLIGHT_COUNT).map(|_| row()).collect_view();
        view! {
            <div>
                <h3 class=TITLE_CLASS>{title}</h3>
                <ul class=LIST_CLASS>{rows}</ul>
            </div>
        }
    };
    let lists = [LOWEST_FLOATS, HIGHEST_FLOATS, STACKS].map(list);
    view! { <div class=GRID_CLASS>{lists.collect_view()}</div> }
}
