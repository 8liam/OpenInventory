use super::columns::narrow_row_height;
use super::config::{SKELETON_ROWS, WIDE_ROW_HEIGHT, tracks};
use crate::components::data_table::{
    Align, DataTableSkeleton, SkeletonColumn, SkeletonCompact, Track,
};
use crate::components::item_cell::IMAGE_SIZE;
use crate::components::skeleton::Skeleton;
use crate::view::Slot;
use leptos::prelude::*;
use oi_core::copy::{accounts, item_columns, items};

fn text_bar(class: &'static str) -> Slot {
    Slot::new(move || view! { <Skeleton class=class /> })
}

fn item_placeholder() -> impl IntoView {
    let size = format!("width: {IMAGE_SIZE}px; height: {IMAGE_SIZE}px");
    view! {
        <div class="flex min-w-0 items-center gap-3">
            <Skeleton class="shrink-0 rounded-md" style=size />
            <div class="min-w-0">
                <Skeleton class="mb-0.5 h-[11px] w-16" />
                <Skeleton class="h-4 w-44 max-w-full" />
            </div>
        </div>
    }
}

fn left(header: &'static str, track: Track, cell: Slot) -> SkeletonColumn {
    SkeletonColumn {
        header,
        align: Align::Left,
        track,
        cell,
    }
}

fn right(header: &'static str, track: Track, cell: Slot) -> SkeletonColumn {
    SkeletonColumn {
        align: Align::Right,
        ..left(header, track, cell)
    }
}

/// ItemTable's frame (same columns at the same breakpoints) with placeholder rows.
#[component]
pub fn ItemTableSkeleton(
    #[prop(default = true)] show_location: bool,
    /// Reserves the Account column of the all-accounts view.
    #[prop(optional)]
    show_account: bool,
    /// Reserves the checkbox column so the real table does not shift sideways.
    #[prop(optional)]
    selectable: bool,
) -> impl IntoView {
    let blank = Slot::new(|| ());
    let item = |track| left(item_columns::ITEM, track, Slot::new(item_placeholder));
    let price = |track| right(item_columns::PRICE, track, text_bar("h-4 w-14"));
    let inspect = right("", tracks::INSPECT, blank.clone());
    let account =
        show_account.then(|| left(accounts::COLUMN, tracks::ACCOUNT, text_bar("h-4 w-20")));
    let location = show_location.then(|| {
        left(
            item_columns::LOCATION,
            tracks::LOCATION,
            text_bar("h-4 w-28"),
        )
    });
    let columns = [Some(item(tracks::ITEM)), account, location]
        .into_iter()
        .flatten()
        .chain([
            left(item_columns::TYPE, tracks::TYPE, text_bar("h-4 w-16")),
            right(item_columns::FLOAT, tracks::FLOAT, text_bar("h-4 w-14")),
            right(items::HIGHLIGHTS, tracks::HIGHLIGHTS, blank),
            price(tracks::PRICE),
            inspect.clone(),
        ])
        .collect::<Vec<_>>();
    let compact = SkeletonCompact {
        columns: vec![
            item(tracks::ITEM_NARROW),
            price(tracks::PRICE_NARROW),
            inspect,
        ],
        row_height: narrow_row_height(show_account),
    };
    view! {
        <DataTableSkeleton
            columns=columns
            compact=compact
            row_height=WIDE_ROW_HEIGHT
            rows=SKELETON_ROWS
            selectable=selectable
        />
    }
}
