use super::config::{CARD_CLASS, DESCRIPTION_CLASS, HEADER_CLASS, ROOT_CLASS, TITLE_CLASS};
use crate::dom::use_id;
use crate::view::{Slot, shown};
use leptos::prelude::*;

/// A titled card of settings rows separated by hairlines.
#[component]
pub fn SettingsSection(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] description: MaybeProp<String>,
    /// A control beside the title, such as an add button.
    #[prop(optional, into)]
    action: Option<Slot>,
    /// Content sits directly under the title instead of in a bordered card (pickers made of cards).
    #[prop(optional)]
    plain: bool,
    /// Rows (or one list of them); hairlines separate the direct children.
    children: Children,
) -> impl IntoView {
    let title_id = use_id();
    let description =
        move || shown(description).map(|text| view! { <p class=DESCRIPTION_CLASS>{text}</p> });
    let content = if plain {
        children()
    } else {
        view! { <div class=CARD_CLASS>{children()}</div> }.into_any()
    };
    view! {
        <section aria-labelledby=title_id class=ROOT_CLASS>
            <header class=HEADER_CLASS>
                <div>
                    <h2 id=title_id.clone() class=TITLE_CLASS>
                        {title}
                    </h2>
                    {description}
                </div>
                {action.map(|action| action.render())}
            </header>
            {content}
        </section>
    }
}
