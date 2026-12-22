use super::config::{
    ACTIONS_CLASS, BODY, BODY_CLASS, DETAIL_CLASS, HEADING_ID, RELOAD, ROOT_CLASS, TITLE,
    TITLE_CLASS,
};
use crate::components::button::{Button, ButtonVariant};
use crate::dom::reload_page;
use leptos::prelude::*;

/// The last resort when the app panics: a landmarked page with a heading and a way back, instead
/// of a page that no longer answers. It stands alone, so it relies on nothing the shell provides.
#[component]
pub fn RootError(
    /// What the panic said, if anything.
    #[prop(into)]
    detail: String,
) -> impl IntoView {
    let detail = (!detail.is_empty()).then(|| view! { <p class=DETAIL_CLASS>{detail}</p> });
    view! {
        <main class=ROOT_CLASS aria-labelledby=HEADING_ID>
            <h1 id=HEADING_ID class=TITLE_CLASS>
                {TITLE}
            </h1>
            <p class=BODY_CLASS>{BODY}</p>
            {detail}
            <div class=ACTIONS_CLASS>
                <Button variant=ButtonVariant::Primary on:click=|_| reload_page()>
                    {RELOAD}
                </Button>
            </div>
        </main>
    }
}
