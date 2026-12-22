use super::config::{
    BASE_CLASS, ICON_CLASS, ICON_SIZE, INTERACTIVE_CLASS, REMOVE_BUTTON_CLASS, REMOVE_ICON_SIZE,
    TEXT_CLASS, tone_class,
};
use crate::icons::{self, Icon, IconRef};
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use oi_core::cn;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChipTone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
}

/// A small label: optional icon, text, a colour tone, and optionally an action (click the chip) or a
/// remove button. The one chip look shared by float, pattern, note, highlight and "+N" labels.
#[component]
pub fn Chip(
    #[prop(optional)] icon: Option<IconRef>,
    #[prop(optional, into)] tone: Signal<ChipTone>,
    #[prop(optional, into)] title: MaybeProp<String>,
    #[prop(optional, into)] class: Signal<String>,
    /// Accessible name when the visible text alone is not enough (an `on_click` chip).
    #[prop(optional, into)]
    aria_label: MaybeProp<String>,
    /// Makes the whole chip a button.
    #[prop(optional, into)]
    on_click: Option<Callback<()>>,
    /// Adds a remove button to the chip's end.
    #[prop(optional, into)]
    on_remove: Option<Callback<()>>,
    #[prop(optional, into)] remove_label: MaybeProp<String>,
    /// Disables the remove button while its action is running.
    #[prop(optional, into)]
    removing: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let content = view! {
        {icon.map(|icon| view! { <Icon icon=icon size=ICON_SIZE class=ICON_CLASS /> })}
        <span class=TEXT_CLASS>{children()}</span>
    };
    let style = move || cn!(BASE_CLASS, tone_class(tone.get()), class.get());

    if let Some(on_click) = on_click {
        return view! {
            <button
                type="button"
                title=move || title.get()
                aria-label=move || aria_label.get()
                class=move || cn!(style(), INTERACTIVE_CLASS)
                on:click=move |_| on_click.run(())
            >
                {content}
            </button>
        }
        .into_any();
    }
    let remove = on_remove.map(|on_remove| {
        let on_click = move |event: MouseEvent| {
            event.stop_propagation();
            on_remove.run(());
        };
        view! {
            <button
                type="button"
                aria-label=move || remove_label.get()
                title=move || remove_label.get()
                disabled=removing
                class=REMOVE_BUTTON_CLASS
                on:click=on_click
            >
                <Icon icon=&icons::X size=REMOVE_ICON_SIZE />
            </button>
        }
    });
    view! {
        <span title=move || title.get() class=style>
            {content}
            {remove}
        </span>
    }
    .into_any()
}
