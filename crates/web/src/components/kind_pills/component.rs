use super::config::{COUNT_CLASS, PLACEHOLDER_CLASS, ROOT_CLASS};
use crate::components::pill::Pill;
use crate::components::skeleton::Skeleton;
use leptos::prelude::*;
use oi_core::cases::types::{KindCounts, OpeningKind};
use oi_core::copy::cases::kind_copy;
use oi_core::utils::format::format_integer;

/// Switches the whole page between cases, souvenirs, capsules, trade-ups and drops.
#[component]
pub fn KindPills(
    #[prop(into)] selected: Signal<OpeningKind>,
    /// Omit while loading: pills keep their labels and show a placeholder count.
    #[prop(optional, into)]
    counts: MaybeProp<KindCounts>,
    #[prop(into)] on_select: Callback<OpeningKind>,
) -> impl IntoView {
    let pill = move |kind: OpeningKind| {
        let count = move || match counts.get() {
            Some(counts) => {
                let count = format_integer(counts.get(kind).into());
                view! { <span class=COUNT_CLASS>{count}</span> }.into_any()
            }
            None => view! { <Skeleton class=PLACEHOLDER_CLASS /> }.into_any(),
        };
        view! {
            <Pill
                active=Signal::derive(move || selected.get() == kind)
                disabled=Signal::derive(move || counts.get().is_none())
                on_click=move |()| on_select.run(kind)
            >
                {kind_copy(kind).pill}
                " "
                {count}
            </Pill>
        }
    };
    let pills = OpeningKind::ALL.iter().copied().map(pill).collect_view();
    view! {
        <div role="group" class=ROOT_CLASS>
            {pills}
        </div>
    }
}
