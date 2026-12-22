use super::config::{
    BELT_CLASS, CONVEYOR_CLASS, DOCK_CLASS, DOCK_COUNT_CLASS, DOCK_NAME_CLASS, DOCK_RIGHT_CLASS,
    ROLLER_SIZE, ROLLER_SPACING, ROLLERS_CLASS, TILE_CLASS,
};
use crate::dom::use_id;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::utils::format::format_integer;

/// Two docks and a belt. The Game Coordinator confirms each move on its own, so one tile rides at
/// a time.
#[component]
pub fn Conveyor(
    #[prop(into)] from_name: Signal<String>,
    #[prop(into)] to_name: Signal<String>,
    /// Items still waiting at the source dock.
    #[prop(into)]
    remaining: Signal<u32>,
    /// Items already at the destination dock.
    #[prop(into)]
    moved: Signal<u32>,
) -> impl IntoView {
    let rollers_id = use_id();
    let roller = ROLLER_SIZE / 2;
    let count = |count: Signal<u32>| move || format_integer(f64::from(count.get()));
    view! {
        <div class=CONVEYOR_CLASS aria-hidden="true">
            <div class=DOCK_CLASS>
                <span class=DOCK_NAME_CLASS>{from_name}</span>
                <span class=DOCK_COUNT_CLASS>{count(remaining)}</span>
            </div>
            <div class=BELT_CLASS>
                <svg class=ROLLERS_CLASS preserveAspectRatio="none">
                    <defs>
                        <pattern
                            id=rollers_id
                            width=ROLLER_SPACING
                            height=ROLLER_SIZE
                            patternUnits="userSpaceOnUse"
                        >
                            <circle
                                cx=ROLLER_SPACING / 2
                                cy=roller
                                r=roller
                                fill="currentColor"
                            ></circle>
                        </pattern>
                    </defs>
                    <rect width="100%" height="100%" fill=format!("url(#{rollers_id})")></rect>
                </svg>
                <span class=TILE_CLASS></span>
            </div>
            <div class=cn!(DOCK_CLASS, DOCK_RIGHT_CLASS)>
                <span class=DOCK_NAME_CLASS>{to_name}</span>
                <span class=DOCK_COUNT_CLASS>{count(moved)}</span>
            </div>
        </div>
    }
}
