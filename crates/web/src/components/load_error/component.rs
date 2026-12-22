use super::config::{
    BODY_CLASS, BUSY_CLASS, DEFAULT_TITLE, ICON_SIZE, MESSAGE_CLASS, RETRY, RETRYING, ROOT_CLASS,
    SPIN_CLASS, TITLE_CLASS,
};
use crate::components::button::Button;
use crate::dom::aria;
use crate::icons::{self, Icon};
use leptos::prelude::*;

/// A failed load or action: what went wrong and a way to try again, in place of an endless skeleton.
#[component]
pub fn LoadError(
    /// What failed; defaults to the page load.
    #[prop(default = DEFAULT_TITLE.into(), into)]
    title: Signal<String>,
    /// Why the load failed, as the server or browser reported it.
    #[prop(into)]
    message: Signal<String>,
    #[prop(into)] on_retry: Callback<()>,
    /// A retry is in flight: the button stays mounted and focusable, but presses are ignored.
    #[prop(optional, into)]
    retrying: Signal<bool>,
) -> impl IntoView {
    let while_retrying = move |class: &'static str| if retrying.get() { class } else { "" };
    let on_click = move |_| {
        if !retrying.get_untracked() {
            on_retry.run(());
        }
    };
    view! {
        <div role="alert" class=ROOT_CLASS>
            <div class=BODY_CLASS>
                <p class=TITLE_CLASS>{title}</p>
                <p class=MESSAGE_CLASS>{message}</p>
            </div>
            // Stays focusable while retrying (a disabled button would drop focus to the page); a press is ignored.
            <Button
                small=true
                class=move || while_retrying(BUSY_CLASS)
                attr:aria-disabled=move || aria(retrying.get())
                on:click=on_click
            >
                <Icon
                    icon=&icons::REFRESH_CW
                    size=ICON_SIZE
                    class=move || while_retrying(SPIN_CLASS)
                />
                {move || if retrying.get() { RETRYING } else { RETRY }}
            </Button>
        </div>
    }
}
