//! Every case of `tools/goldens/data-table.cases.tsx`, drawn by the Rust table.

use super::samples::{CSS, Row, columns, compact, many_rows, row_key, rows, sort, wide_columns};
use crate::support::{Golden, all, click, find, mount};
use leptos::prelude::*;
use oi_web::components::data_table::{
    Align, DataTable, DataTableSelection, DataTableSkeleton, SkeletonColumn, SortDirection, Track,
};
use oi_web::view::Slot;
use std::collections::HashSet;
use std::sync::Arc;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/data-table.json");

/// Mounts a view under the test's stylesheet and hands back the element around it.
macro_rules! mount_styled {
    ($($view:tt)*) => {
        mount(move || {
            let drawn = view! { $($view)* };
            view! {
                <style>{CSS}</style>
                <section>{drawn}</section>
            }
        })
        .await
    };
}

macro_rules! same_dom {
    ($name:literal, $($view:tt)*) => {{
        let host = mount_styled!($($view)*);
        Golden::new(GOLDEN).assert($name, &find(&host, "section"));
    }};
}

#[wasm_bindgen_test]
async fn tables() {
    let on_row_click = |_: Arc<Row>| ();
    same_dom!("plain", <DataTable rows=rows() columns=columns() row_key=row_key />);
    same_dom!(
        "sorted by price",
        <DataTable
            rows=rows()
            columns=columns()
            row_key=row_key
            initial_sort=sort("price", SortDirection::Desc)
            on_row_click=on_row_click
        />
    );
    same_dom!("empty", <DataTable rows=vec![] columns=columns() row_key=row_key />);
    same_dom!("windowed", <DataTable rows=many_rows(200) columns=columns() row_key=row_key />);
    same_dom!(
        "compact",
        <DataTable
            rows=rows()
            columns=wide_columns()
            compact=compact()
            row_key=row_key
            initial_sort=sort("name", SortDirection::Asc)
        />
    );
}

#[wasm_bindgen_test]
async fn a_table_sorted_by_its_header() {
    let host = mount_styled!(<DataTable rows=rows() columns=columns() row_key=row_key />);
    let header = all(&host, "button").remove(0);
    click(&header).await;
    click(&header).await;
    Golden::new(GOLDEN).assert("sorted by a click, twice", &find(&host, "section"));
}

#[wasm_bindgen_test]
async fn a_table_with_a_selection() {
    let selection = DataTableSelection {
        selected: Signal::stored(HashSet::from(["2".to_owned()])),
        on_toggle: Callback::new(|_| ()),
        on_toggle_all: Callback::new(|_| ()),
    };
    same_dom!(
        "selection",
        <DataTable rows=rows() columns=columns() row_key=row_key selection=selection />
    );
}

#[wasm_bindgen_test]
async fn the_skeleton() {
    let column = |header, align, track| SkeletonColumn {
        header,
        align,
        track,
        cell: Slot::new(|| view! { <i>"cell"</i> }),
    };
    let columns = vec![
        column("Name", Align::Left, Track::new("2fr").min(200.0)),
        column("Price", Align::Right, Track::new("80px")),
    ];
    same_dom!("skeleton", <DataTableSkeleton rows=2 selectable=true columns=columns />);
}
