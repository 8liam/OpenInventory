use super::config::{BODY_CLASS, BODY_WITH_TITLE_CLASS, HEADER_CLASS, ROOT_CLASS, TITLE_CLASS};
use crate::view::{Slot, shown};
use leptos::prelude::*;
use oi_core::cn;

/// A card, with its title and the title's action in a header when it has one.
#[component]
pub fn Panel(
    #[prop(optional, into)] title: MaybeProp<String>,
    #[prop(optional, into)] action: Option<Slot>,
    #[prop(optional, into)] class: Signal<String>,
    children: Children,
) -> impl IntoView {
    // The header stays put while the title's text changes, so its action keeps focus.
    let titled = Memo::new(move |_| shown(title).is_some());
    let header = move || {
        titled.get().then(|| {
            view! {
                <header class=HEADER_CLASS>
                    <h2 class=TITLE_CLASS>{move || title.get()}</h2>
                    {action.as_ref().map(Slot::render)}
                </header>
            }
        })
    };
    view! {
        <section class=move || cn!(ROOT_CLASS, class.get())>
            {header}
            <div class=move || {
                if titled.get() { BODY_WITH_TITLE_CLASS } else { BODY_CLASS }
            }>{children()}</div>
        </section>
    }
}
