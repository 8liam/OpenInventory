use super::config::{
    LOADING_CLASS, SKELETON_CARD_CLASS, SKELETON_CARDS, SKELETON_OUTCOME_CLASS, SKELETON_OUTCOMES,
    SKELETON_OUTCOMES_CLASS, SKELETON_SUBTITLE_CLASS, SKELETON_TITLE_CLASS,
};
use crate::components::loading_region::LoadingRegion;
use crate::components::skeleton::Skeleton;
use leptos::prelude::*;

/// Placeholders while the search for contracts runs.
#[component]
pub fn FinderSkeleton() -> impl IntoView {
    let outcomes = || {
        (0..SKELETON_OUTCOMES)
            .map(|_| view! { <Skeleton class=SKELETON_OUTCOME_CLASS /> })
            .collect_view()
    };
    let card = move |_| {
        view! {
            <div class=SKELETON_CARD_CLASS>
                <Skeleton class=SKELETON_TITLE_CLASS />
                <Skeleton class=SKELETON_SUBTITLE_CLASS />
                <div class=SKELETON_OUTCOMES_CLASS>{outcomes()}</div>
            </div>
        }
    };
    view! {
        <LoadingRegion class=LOADING_CLASS>
            {(0..SKELETON_CARDS).map(card).collect_view()}
        </LoadingRegion>
    }
}
