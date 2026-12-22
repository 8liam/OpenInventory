use super::config::{ITEM_CLASS, LIST_CLASS, ROW_CLASS};
use crate::components::skeleton::Skeleton;
use leptos::prelude::*;

/// BarList's rows: a label/value line and the thin share bar under it.
#[component]
pub fn BarListSkeleton(rows: usize) -> impl IntoView {
    let row = |_| {
        view! {
            <li class=ITEM_CLASS>
                <div class=ROW_CLASS>
                    <Skeleton class="h-lh w-24" />
                    <Skeleton class="h-lh w-28" />
                </div>
                <Skeleton class="h-1.5" />
            </li>
        }
    };
    view! { <ul class=LIST_CLASS>{(0..rows).map(row).collect_view()}</ul> }
}
