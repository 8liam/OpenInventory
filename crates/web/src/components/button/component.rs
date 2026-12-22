use super::config::{BASE_CLASS, REGULAR_CLASS, SMALL_CLASS, variant_class};
use leptos::html;
use leptos::prelude::*;
use oi_core::cn;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Destructive,
    DestructiveOutline,
}

/// The app's button. Events and any other attribute go on it as on an element:
/// `<Button on:click=save attr:aria-label="Save">`.
#[component]
pub fn Button(
    #[prop(optional, into)] variant: Signal<ButtonVariant>,
    #[prop(optional)] small: bool,
    #[prop(optional, into)] class: Signal<String>,
    /// Submits the form it is in.
    #[prop(optional)]
    submit: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] node_ref: NodeRef<html::Button>,
    children: Children,
) -> impl IntoView {
    let size = if small { SMALL_CLASS } else { REGULAR_CLASS };
    view! {
        <button
            type=if submit { "submit" } else { "button" }
            class=move || cn!(BASE_CLASS, variant_class(variant.get()), size, class.get())
            disabled=disabled
            node_ref=node_ref
        >
            {children()}
        </button>
    }
}
