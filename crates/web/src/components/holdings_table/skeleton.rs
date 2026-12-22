use super::component::TableHead;
use super::config::{LIST_CLASS, LIST_ITEM_CLASS, TABLE_CLASS, THUMB_SIZE};
use crate::components::skeleton::Skeleton;
use leptos::prelude::*;
use oi_core::storage::config::dashboard::TOP_HOLDING_COUNT;

fn thumb() -> impl IntoView {
    let style = format!("width: {THUMB_SIZE}px; height: {THUMB_SIZE}px");
    view! { <Skeleton class="shrink-0 rounded-md" style=style /> }
}

/// HoldingsTable's markup with the data cells swapped for placeholders.
#[component]
pub fn HoldingsTableSkeleton() -> impl IntoView {
    let list_item = |_| {
        view! {
            <li class=LIST_ITEM_CLASS>
                <div class="flex items-center gap-3">
                    {thumb()} <div class="min-w-0 flex-1">
                        <Skeleton class="mb-1 h-3 w-24 max-w-full" />
                        <Skeleton class="h-4 w-40 max-w-full" />
                    </div>
                </div>
                <div class="mt-2 flex justify-between gap-3">
                    <Skeleton class="h-3 w-12" />
                    <Skeleton class="h-3 w-24" />
                </div>
                <Skeleton class="ml-auto mt-1 h-4 w-28" />
            </li>
        }
    };
    let row = |_| {
        view! {
            <tr class="border-t">
                <td class="py-2">
                    <div class="flex min-w-0 items-center gap-3">
                        {thumb()} <div class="min-w-0">
                            <Skeleton class="mb-0.5 h-[11px] w-16" />
                            <Skeleton class="h-4 w-44" />
                        </div>
                    </div>
                </td>
                <td class="py-2">
                    <Skeleton class="ml-auto h-4 w-3" />
                </td>
                <td class="py-2">
                    <Skeleton class="ml-auto h-4 w-[62px]" />
                </td>
                <td class="py-2">
                    <Skeleton class="ml-auto h-4 w-[62px]" />
                </td>
            </tr>
        }
    };
    view! {
        <ul class=LIST_CLASS aria-hidden="true">
            {(0..TOP_HOLDING_COUNT).map(list_item).collect_view()}
        </ul>
        <table class=TABLE_CLASS>
            <TableHead />
            <tbody>{(0..TOP_HOLDING_COUNT).map(row).collect_view()}</tbody>
        </table>
    }
}
