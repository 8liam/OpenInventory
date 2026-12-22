use super::config::ICON_SIZE;
use crate::components::button::Button;
use crate::icons::{self, Icon};
use leptos::prelude::*;

/// Filters hid every row: say so, and offer the one click that brings the rows back.
#[component]
pub fn FilteredEmpty(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] body: Signal<String>,
    #[prop(into)] action_label: Signal<String>,
    #[prop(into)] on_action: Callback<()>,
) -> impl IntoView {
    view! {
        <div
            role="status"
            class="flex flex-col items-center gap-2 rounded-lg border bg-card px-6 py-10 text-center"
        >
            <Icon icon=&icons::SEARCH_X size=ICON_SIZE class="text-muted-foreground" />
            <p class="font-medium">{title}</p>
            <p class="max-w-sm text-muted-foreground">{body}</p>
            <Button small=true class="mt-2" on:click=move |_| on_action.run(())>
                {action_label}
            </Button>
        </div>
    }
}
