//! `data-table.test.tsx`, ported, and what only shows in a browser with a layout: keyboard
//! movement, windowing, and rows that stay put.

use super::samples::{
    CSS, Row, columns, compact, many_rows, row, row_key, rows, sort, wide_columns,
};
use crate::support::{
    Mounted, all, click, exists, find, fire, focused, maybe, mount, named, press, settle, sleep,
    text_of,
};
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use oi_web::components::data_table::{
    DataTable, DataTableSelection, SELECT_ALL_LABEL, SELECT_ROW_LABEL, SortDirection,
};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, HtmlInputElement};

const BODY_ROW: &str = "[data-row-index]";
const SCROLLER: &str = ".overflow-auto";

macro_rules! mount_table {
    ($($props:tt)*) => {
        mount(move || {
            view! {
                <style>{CSS}</style>
                <DataTable row_key=row_key $($props)* />
            }
        })
        .await
    };
}

fn names<M: Mountable>(host: &Mounted<M>) -> Vec<String> {
    all(host, BODY_ROW)
        .iter()
        .map(|row| text_of(&find(row, "[role=gridcell] b")))
        .collect()
}

fn focused_row() -> Option<String> {
    focused()?.get_attribute("data-row-index")
}

fn checkbox(host: &HtmlElement, label: &str) -> HtmlInputElement {
    named(host, "input", label).unchecked_into()
}

#[wasm_bindgen_test]
async fn a_header_sorts_descending_first_then_ascending() {
    let host = mount_table!(rows=rows() columns=columns());
    assert_eq!(names(&host), ["Bravo", "Alpha", "Charlie"]);
    let header = all(&host, "[role=columnheader]").remove(0);
    let button = find(&header, "button");
    click(&button).await;
    assert_eq!(names(&host), ["Charlie", "Bravo", "Alpha"]);
    assert_eq!(
        header.get_attribute("aria-sort").as_deref(),
        Some("descending")
    );
    click(&button).await;
    assert_eq!(names(&host), ["Alpha", "Bravo", "Charlie"]);
    assert_eq!(
        header.get_attribute("aria-sort").as_deref(),
        Some("ascending")
    );
    assert_eq!(focused(), Some(button));
}

#[wasm_bindgen_test]
async fn missing_values_stay_last_whichever_the_direction() {
    let host = mount_table!(rows=rows() columns=columns());
    let price = all(&host, "button").remove(1);
    click(&price).await;
    assert_eq!(names(&host), ["Bravo", "Charlie", "Alpha"]);
    click(&price).await;
    assert_eq!(names(&host), ["Charlie", "Bravo", "Alpha"]);
}

#[wasm_bindgen_test]
async fn texts_sort_as_a_reader_expects() {
    let accented = ["zebra", "Éclair", "apple", "Fox"];
    let rows: Vec<_> = (0..)
        .zip(accented)
        .map(|(id, name)| row(id, name, None))
        .collect();
    let host = mount_table!(
        rows=rows columns=columns() initial_sort=sort("name", SortDirection::Asc)
    );
    assert_eq!(names(&host), ["apple", "Éclair", "Fox", "zebra"]);
}

#[wasm_bindgen_test]
async fn a_row_reports_its_click_and_enter() {
    let clicked = RwSignal::new(Vec::new());
    let report = move |row: Arc<Row>| clicked.update(|clicked| clicked.push(row.id));
    let host = mount_table!(rows=rows() columns=columns() on_row_click=report);
    let second = all(&host, BODY_ROW).remove(1);
    click(&second).await;
    assert_eq!(focused(), Some(second));
    press("ArrowDown").await;
    press("Enter").await;
    assert_eq!(clicked.get_untracked(), [2, 3]);
}

#[wasm_bindgen_test]
async fn a_selection_has_a_checkbox_per_row_and_one_for_all() {
    let selected = RwSignal::new(HashSet::from(["2".to_owned()]));
    let toggled = RwSignal::new(Vec::new());
    let selection = DataTableSelection {
        selected: selected.into(),
        on_toggle: Callback::new(move |key: String| {
            toggled.update(|toggled| toggled.push(key.clone()));
            selected.update(|selected| {
                if !selected.remove(&key) {
                    selected.insert(key);
                }
            });
        }),
        on_toggle_all: Callback::new(move |checked: bool| {
            let keys = rows()
                .into_iter()
                .map(|row| row_key(&row))
                .filter(|_| checked);
            selected.set(keys.collect());
        }),
    };
    let host = mount_table!(rows=rows() columns=columns() selection=selection);
    let select_all = checkbox(&host, SELECT_ALL_LABEL);
    assert!(select_all.indeterminate() && !select_all.checked());
    let body = all(&host, BODY_ROW);
    assert_eq!(
        body[1].get_attribute("aria-selected").as_deref(),
        Some("true")
    );

    // The box toggles its row once; a click on the row does the same.
    let first = checkbox(&body[0], SELECT_ROW_LABEL);
    click(&first).await;
    assert_eq!(toggled.get_untracked(), ["1"]);
    assert!(first.checked());
    click(&body[2]).await;
    assert_eq!(toggled.get_untracked(), ["1", "3"]);
    // The label around a box is its hit area: one click there, one toggle.
    for _ in 0..2 {
        click(&find(&body[2], "label")).await;
    }
    assert_eq!(toggled.get_untracked(), ["1", "3", "3", "3"]);
    assert!(select_all.checked() && !select_all.indeterminate());
    click(&select_all).await;
    assert!(selected.read_untracked().is_empty());
    assert_eq!(
        body[1].get_attribute("aria-selected").as_deref(),
        Some("false")
    );
}

#[wasm_bindgen_test]
async fn no_rows_leave_a_message_outside_any_rowgroup() {
    let data = RwSignal::new(Vec::new());
    let host = mount_table!(rows=data columns=columns());
    assert_eq!(all(&host, "[role=row]").len(), 1);
    assert!(!exists(&host, "[role=rowgroup]"));
    data.set(rows());
    settle().await;
    assert!(exists(&host, "[role=rowgroup]"));
    assert_eq!(names(&host).len(), 3);
}

#[wasm_bindgen_test]
async fn only_the_rows_near_the_view_are_mounted() {
    let host = mount_table!(rows=many_rows(5_000) columns=columns());
    let scroller = find(&host, SCROLLER);
    assert_eq!(scroller.scroll_height(), 200_000);
    assert_eq!(names(&host).len(), 32);
    scroller.set_scroll_top(100_000);
    fire(&scroller, "scroll").await;
    let shown = names(&host);
    assert_eq!(shown.first().map(String::as_str), Some("Row 2488"));
    assert!(shown.len() < 50);
    // The row in the tab order went with the scroll, so the first mounted one stands in.
    let tabbable = all(&host, "[data-row-index][tabindex='0']");
    assert_eq!(tabbable.len(), 1);
    assert_eq!(
        tabbable[0].get_attribute("data-row-index").as_deref(),
        Some("2488")
    );
}

#[wasm_bindgen_test]
async fn keys_move_the_focus_and_bring_the_row_into_view() {
    let host = mount_table!(rows=many_rows(5_000) columns=columns());
    find(&host, BODY_ROW).focus().unwrap();
    let steps = [
        ("ArrowDown", "1"),
        ("PageDown", "21"),
        ("ArrowUp", "20"),
        ("End", "4999"),
        ("PageUp", "4979"),
        ("Home", "0"),
        ("ArrowUp", "0"),
    ];
    for (key, index) in steps {
        press(key).await;
        assert_eq!(focused_row().as_deref(), Some(index), "after {key}");
        let row = focused().unwrap().get_bounding_client_rect();
        let view = find(&host, SCROLLER).get_bounding_client_rect();
        assert!(
            row.top() >= view.top() - 1.0 && row.bottom() <= view.bottom() + 1.0,
            "{key}"
        );
    }
}

#[wasm_bindgen_test]
async fn a_row_keeps_its_element_through_a_search() {
    let everything = many_rows(100);
    let data = RwSignal::new(everything.clone());
    let host = mount_table!(rows=data columns=columns());
    let kept = all(&host, BODY_ROW).remove(5);
    let cell = find(&kept, "b");
    kept.focus().unwrap();
    data.set(everything.into_iter().skip(5).step_by(5).collect());
    settle().await;
    assert_eq!(kept.get_attribute("data-row-index").as_deref(), Some("0"));
    assert_eq!(maybe(&kept, "b"), Some(cell));
    assert_eq!(focused(), Some(kept));
}

#[wasm_bindgen_test]
async fn a_new_scroll_key_goes_back_to_the_top() {
    let scroll_key = RwSignal::new("a".to_owned());
    let host = mount_table!(rows=many_rows(500) columns=columns() scroll_key=scroll_key);
    let scroller = find(&host, SCROLLER);
    scroller.set_scroll_top(4_000);
    fire(&scroller, "scroll").await;
    assert_eq!(scroller.scroll_top(), 4_000);
    scroll_key.set("b".to_owned());
    settle().await;
    assert_eq!(scroller.scroll_top(), 0);
}

#[wasm_bindgen_test]
async fn a_narrow_table_goes_compact_and_sorts_from_its_menu() {
    let host = mount_table!(rows=rows() columns=wide_columns() compact=compact());
    assert_eq!(names(&host), ["Bravo", "Alpha", "Charlie"]);
    click(&named(&host, "[role=combobox]", "Sort by")).await;
    let by_name = all(&host, "[role=option]").remove(1);
    click(&by_name).await;
    assert_eq!(names(&host), ["Alpha", "Bravo", "Charlie"]);

    // With room for every column, the full layout and its headers are back.
    find(&host, SCROLLER)
        .set_attribute("style", "width: 4000px")
        .unwrap();
    sleep(Duration::from_millis(100)).await;
    assert!(!exists(&host, "[role=combobox]"));
    assert_eq!(all(&host, "[role=columnheader]").len(), 4);
    assert_eq!(names(&host), ["Alpha", "Bravo", "Charlie"]);
}
