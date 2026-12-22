use super::config::{CENTER, RADIUS, SIZE, STROKE_WIDTH, VIEW_BOX};
use crate::dom::px;
use leptos::prelude::*;

/// A ring the size of the real donut, so the chart pops in without moving anything.
#[component]
pub fn DonutChartSkeleton() -> impl IntoView {
    view! {
        <div class="mx-auto" style:width=px(SIZE) style:height=px(SIZE)>
            <svg viewBox=VIEW_BOX width=SIZE height=SIZE aria-hidden="true">
                <circle
                    cx=CENTER
                    cy=CENTER
                    r=RADIUS
                    fill="none"
                    stroke-width=STROKE_WIDTH
                    class="skeleton-ring"
                ></circle>
            </svg>
        </div>
    }
}
