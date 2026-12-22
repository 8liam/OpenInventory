use super::config::{BODY_CLASS, ICON_CLASS, ICON_SIZE, ROOT_CLASS, TITLE_CLASS};
use crate::icons::{Icon, IconRef};
use leptos::prelude::*;

/// A section with nothing to show: a headline and a quieter reason, so empty never reads as broken.
#[component]
pub fn EmptyState(
    #[prop(into)] icon: Signal<IconRef>,
    /// The one-line headline: what is missing.
    #[prop(into)]
    title: Signal<String>,
    /// Quieter detail: why, or what to try next.
    #[prop(into)]
    body: Signal<String>,
) -> impl IntoView {
    view! {
        <div class=ROOT_CLASS>
            <Icon icon=icon size=ICON_SIZE class=ICON_CLASS />
            <div class="min-w-0">
                <p class=TITLE_CLASS>{title}</p>
                <p class=BODY_CLASS>{body}</p>
            </div>
        </div>
    }
}
