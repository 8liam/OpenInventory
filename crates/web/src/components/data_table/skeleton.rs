use super::config::{
    FRAME_CLASS, HEADER_CLASS, RIGHT_ALIGNED_CLASS, ROW_HEIGHT, SKELETON_CELL_CLASS,
    SKELETON_CHECKBOX_CLASS, SKELETON_COUNT_CLASS, SKELETON_FOOTER_CLASS, SKELETON_HEADER_CLASS,
    SKELETON_NUMERIC_CELL_CLASS, SKELETON_ROW_CLASS, SKELETON_SCROLL_CLASS,
};
use super::fit::Fittable;
use super::fitted::use_fitted_columns;
use super::types::{Align, Track};
use crate::components::skeleton::Skeleton;
use crate::dom::px;
use crate::view::Slot;
use leptos::prelude::*;
use oi_core::cn;

#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonColumn {
    pub header: &'static str,
    pub align: Align,
    pub track: Track,
    /// Placeholder shown in this column's cell of every row.
    pub cell: Slot,
}

impl Fittable for SkeletonColumn {
    fn track(&self) -> Track {
        self.track
    }
}

/// The compact layout, chosen by the same width rule as the table's.
#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonCompact {
    pub columns: Vec<SkeletonColumn>,
    pub row_height: f64,
}

/// DataTable's frame: real headers and grid, placeholder rows, clipped to the available height.
/// It is decorative (hidden from assistive tech); the surrounding LoadingRegion announces loading.
#[component]
pub fn DataTableSkeleton(
    columns: Vec<SkeletonColumn>,
    #[prop(optional, into)] compact: Option<SkeletonCompact>,
    #[prop(default = ROW_HEIGHT)] row_height: f64,
    rows: usize,
    #[prop(optional)] selectable: bool,
) -> impl IntoView {
    let compact_height = compact
        .as_ref()
        .map_or(row_height, |compact| compact.row_height);
    let compact_columns = Signal::stored(compact.map(|compact| compact.columns));
    let fitted = use_fitted_columns(Signal::stored(columns), compact_columns, selectable);
    let checkbox = move || selectable.then(|| view! { <Skeleton class=SKELETON_CHECKBOX_CLASS /> });

    let headers = move || {
        let header = |column: SkeletonColumn| {
            let right = (column.align == Align::Right).then_some(RIGHT_ALIGNED_CLASS);
            view! { <div class=cn!(SKELETON_HEADER_CLASS, right)>{column.header}</div> }
        };
        fitted.columns().into_iter().map(header).collect_view()
    };
    let cells = move || {
        let cell = |column: SkeletonColumn| {
            let right = (column.align == Align::Right).then_some(SKELETON_NUMERIC_CELL_CLASS);
            view! { <div class=cn!(SKELETON_CELL_CLASS, right)>{column.cell.render()}</div> }
        };
        fitted.columns().into_iter().map(cell).collect_view()
    };
    let row_style = move || {
        let height = if fitted.compact.get() {
            compact_height
        } else {
            row_height
        };
        format!("height: {}; {}", px(height), fitted.grid_style())
    };
    let row = move |_| {
        view! {
            <div class=SKELETON_ROW_CLASS style=row_style>
                {checkbox()}
                {cells}
            </div>
        }
    };
    view! {
        <div aria-hidden="true" class=FRAME_CLASS>
            <div class=HEADER_CLASS style=move || fitted.header_style()>
                {selectable.then(|| view! { <div class=SKELETON_HEADER_CLASS>{checkbox()}</div> })}
                {headers}
            </div>
            <div node_ref=fitted.scroller class=SKELETON_SCROLL_CLASS>
                {(0..rows).map(row).collect_view()}
            </div>
            <div class=SKELETON_FOOTER_CLASS>
                <Skeleton class=SKELETON_COUNT_CLASS />
            </div>
        </div>
    }
}
