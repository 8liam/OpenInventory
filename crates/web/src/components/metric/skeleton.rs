use crate::components::skeleton::Skeleton;
use leptos::prelude::*;

/// Metric's card with its (static) label shown and a placeholder where the value goes.
#[component]
pub fn MetricSkeleton(#[prop(into)] label: Signal<String>) -> impl IntoView {
    view! {
        <div class="rounded-lg border bg-card px-4 py-3.5">
            <p class="text-xs text-muted-foreground">{label}</p>
            <Skeleton class="mt-1 h-[22px] w-28" />
        </div>
    }
}
