use super::config::{DOT_CLASS, HIDDEN_TEXT_CLASS, ROOT_CLASS, TEXT_CLASS, status_class};
use leptos::prelude::*;
use oi_core::accounts::account_names::auth_status_text;
use oi_core::cn;
use oi_core::storage::types::AuthStatus;

/// A coloured dot for an account's connection, always paired with its status as text.
#[component]
pub fn AccountStatusDot(
    #[prop(into)] status: Signal<AuthStatus>,
    /// Replaces the default status text, e.g. a summary for several accounts.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    /// Shows the text beside the dot; otherwise it is screen-reader only.
    #[prop(optional)]
    show_text: bool,
    /// Omits the text entirely, for places where the status is already written out nearby.
    #[prop(optional)]
    decorative: bool,
    #[prop(optional, into)] class: Signal<String>,
) -> impl IntoView {
    let label = move || {
        let own = || auth_status_text(status.get()).to_owned();
        text.get().unwrap_or_else(own)
    };
    let text_class = if show_text {
        TEXT_CLASS
    } else {
        HIDDEN_TEXT_CLASS
    };
    view! {
        <span class=move || cn!(ROOT_CLASS, class.get())>
            <span class=move || cn!(DOT_CLASS, status_class(status.get())) aria-hidden="true"></span>
            {(!decorative).then(|| view! { <span class=text_class>{label}</span> })}
        </span>
    }
}
