//! The data of `tools/goldens/data-table.cases.tsx`.

use leptos::prelude::*;
use oi_web::components::data_table::{
    DataTableColumn, DataTableCompact, SortDirection, SortOption, SortState, Track,
};
use std::sync::Arc;

/// The classes the table's layout rests on (the tests load no stylesheet), and the size of
/// everything the recorder measured, without a scrollbar.
pub const CSS: &str = "
    .absolute { position: absolute; }
    .inset-x-0 { left: 0; right: 0; }
    .overflow-auto, .overflow-hidden {
        overflow: auto; scrollbar-width: none; width: 1280px; height: 800px;
    }";

pub struct Row {
    pub id: u32,
    pub name: String,
    pub price: Option<f64>,
}

pub fn row(id: u32, name: &str, price: Option<f64>) -> Arc<Row> {
    Arc::new(Row {
        id,
        name: name.to_owned(),
        price,
    })
}

pub fn rows() -> Vec<Arc<Row>> {
    vec![
        row(1, "Bravo", Some(20.0)),
        row(2, "Alpha", None),
        row(3, "Charlie", Some(10.0)),
    ]
}

pub fn many_rows(count: u32) -> Vec<Arc<Row>> {
    (0..count)
        .map(|id| row(id, &format!("Row {id}"), Some(f64::from(id))))
        .collect()
}

pub fn row_key(row: &Row) -> String {
    row.id.to_string()
}

pub fn columns() -> Vec<DataTableColumn<Row>> {
    let price = |row: &Arc<Row>| {
        let price = row.price.map(|price| format!("${price}"));
        price.unwrap_or_else(|| "none".to_owned())
    };
    vec![
        DataTableColumn::new(
            "name",
            "Name",
            Track::new("2fr").min(200.0),
            |row: &Arc<Row>| {
                let name = row.name.clone();
                view! { <b>{name}</b> }
            },
        )
        .sorted_by(|row| row.name.clone()),
        DataTableColumn::new("price", "Price", Track::new("80px"), price)
            .right()
            .sorted_by(|row| row.price),
        DataTableColumn::new("menu", "Menu", Track::new("40px"), |_| ()).hide_header(),
        DataTableColumn::new("note", "Note", Track::new("40px"), |_| "n").right(),
    ]
}

/// Wider than the 1280px the table gets, so the compact layout takes over.
pub fn wide_columns() -> Vec<DataTableColumn<Row>> {
    let widen = |mut column: DataTableColumn<Row>| {
        column.track = column.track.min(900.0);
        column
    };
    columns().into_iter().map(widen).collect()
}

pub const fn sort(column_id: &'static str, direction: SortDirection) -> SortState {
    SortState {
        column_id,
        direction,
    }
}

const SORT_OPTIONS: [SortOption; 2] = [
    SortOption {
        id: "price-desc",
        label: "Price, high to low",
        trigger_label: None,
        sort: sort("price", SortDirection::Desc),
    },
    SortOption {
        id: "name-asc",
        label: "Name",
        trigger_label: Some("A to Z"),
        sort: sort("name", SortDirection::Asc),
    },
];

pub fn compact() -> DataTableCompact<Row> {
    DataTableCompact {
        columns: columns().into_iter().take(2).collect(),
        row_height: 64.0,
        sort_options: &SORT_OPTIONS,
        sort_label: "Sort by",
    }
}
