//! The table by itself, on 5000 numbers: what it draws and what it works out.

use crate::harness::Stage;
use gpui::{
    Context, Entity, IntoElement, Render, ScrollDelta, ScrollEvent, TestAppContext, Window, div,
    point, prelude::*, px,
};
use oi_core::items::item_sort_config::SortDirection;
use oi_core::theme::ResolvedScheme;
use oi_ui::components::data_table::{
    Column, Columns, DataTable, Sort, SortValue, TableOptions, Track, config::ROW_HEIGHT,
};
use oi_ui::components::selection::Selection;
use oi_ui::components::text::text;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

const ROWS: u32 = 5000;
const WINDOW: (f32, f32) = (800.0, 640.0);
/// No more fit in the window, without the header and the footer.
const MOST_IN_VIEW: usize = 15;

struct Number {
    key: String,
    value: u32,
}

/// What was asked of the columns since it was last looked at.
#[derive(Clone, Default)]
struct Asked {
    drawn: Rc<RefCell<BTreeSet<u32>>>,
    cells: Rc<Cell<usize>>,
    sort_values: Rc<Cell<usize>>,
}

struct Page {
    table: Entity<DataTable<Number>>,
    rows: Vec<Arc<Number>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.table.clone())
    }
}

fn open(cx: &mut TestAppContext) -> (Stage<Page>, Asked) {
    let asked = Asked::default();
    let columns = {
        let (drawing, sorting) = (asked.clone(), asked.clone());
        let cell = move |row: &Arc<Number>, _, _: &mut Window, _: &mut gpui::App| {
            drawing.drawn.borrow_mut().insert(row.value);
            drawing.cells.set(drawing.cells.get() + 1);
            text(row.value.to_string())
        };
        let column = Column::new("value", "Value", Track::share(1.0, 100.0), cell);
        vec![column.sorted_by(move |row: &Number| {
            sorting.sort_values.set(sorting.sort_values.get() + 1);
            SortValue::Number(row.value.into())
        })]
    };
    let stage = Stage::new(WINDOW, ResolvedScheme::Light, cx, |_, cx| {
        let options = TableOptions {
            columns: Columns {
                full: columns,
                compact: None,
            },
            row_key: |row: &Number| &row.key,
            row_height: ROW_HEIGHT,
            initial_sort: Some(Sort {
                column: "value",
                direction: SortDirection::Asc,
            }),
        };
        let selection = cx.new(|_| Selection::default());
        let rows: Vec<_> = (0..ROWS)
            .rev()
            .map(|value| {
                Arc::new(Number {
                    key: value.to_string(),
                    value,
                })
            })
            .collect();
        let table = cx.new(|cx| {
            let mut table = DataTable::new(options, cx).selectable(selection, cx);
            table.set_rows(rows.clone(), cx);
            table
        });
        Page { table, rows }
    });
    (stage, asked)
}

/// The rows drawn since the last look, in order.
fn drawn(asked: &Asked) -> Vec<u32> {
    asked.cells.set(0);
    asked.drawn.take().into_iter().collect()
}

fn wheel(stage: &mut Stage<Page>, down: f32) {
    stage.cx.simulate_event(ScrollEvent {
        position: point(px(400.0), px(300.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(-down))),
        ..ScrollEvent::default()
    });
    stage.settle();
}

#[gpui::test]
fn only_the_rows_in_view_are_drawn(cx: &mut TestAppContext) {
    let (mut stage, asked) = open(cx);
    let first = drawn(&asked);
    assert!((10..=MOST_IN_VIEW).contains(&first.len()), "{first:?}");
    assert_eq!(first[0], 0);

    stage.settle();
    // One frame: every row in view once, and the first twice more to learn the height of a row.
    assert_eq!(asked.cells.get(), first.len() + 2);

    drawn(&asked);
    wheel(&mut stage, 2500.0 * ROW_HEIGHT);
    let middle = drawn(&asked);
    // The first row is only measured.
    assert_eq!(middle[..2], [0, 2500]);
    assert!(middle.len() <= MOST_IN_VIEW + 2, "{middle:?}");
}

#[gpui::test]
fn values_are_worked_out_only_for_another_order(cx: &mut TestAppContext) {
    let (mut stage, asked) = open(cx);
    let all = ROWS as usize;
    assert_eq!(asked.sort_values.take(), all);
    // A tick, a scroll, a refresh and a filter sort nothing.
    stage.click("3");
    wheel(&mut stage, 400.0);
    stage.update(|page, _, cx| {
        let rows = page.rows.clone();
        page.table.update(cx, |table, cx| table.set_rows(rows, cx));
    });
    stage.update(|page, _, cx| {
        let few = page.rows.iter().filter(|row| row.value % 100 == 7);
        let few = few.cloned().collect();
        page.table.update(cx, |table, cx| {
            table.set_rows(few, cx);
            table.scroll_to_top(cx);
        });
    });
    assert_eq!(asked.sort_values.take(), 0);
    stage.shows(&["7", "107", "50 rows"]);
    assert!(stage.at("7").top() < stage.at("107").top());

    stage.click("Value");
    assert_eq!(asked.sort_values.take(), 50);
    assert!(stage.at("4907").top() < stage.at("4807").top());
}

#[gpui::test]
fn a_page_key_goes_as_far_as_the_rows_in_view(cx: &mut TestAppContext) {
    let (mut stage, asked) = open(cx);
    // A press on a row puts the keyboard on it.
    stage.click("0");
    stage.press("pagedown");
    drawn(&asked);
    stage.press("end");
    let last = drawn(&asked);
    assert_eq!(last.last(), Some(&(ROWS - 1)));
    stage.press("home");
    stage.shows(&["0", "1"]);
}
