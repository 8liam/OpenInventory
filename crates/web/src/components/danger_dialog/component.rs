use super::config::{BODY_CLASS, DIALOG_CLASS, FOOTER_CLASS, ICON_SIZE, WORKING_CLASS};
use crate::components::button::{Button, ButtonVariant};
use crate::dom::{aria, controlled_checkbox, use_id};
use crate::icons::{self, Icon};
use crate::signals::AsyncCallback;
use leptos::ev::Event;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// Confirmation for irreversible actions: spells out the effects and needs a tick box.
#[component]
pub fn DangerDialog(
    #[prop(into)] open: Signal<bool>,
    #[prop(into)] title: Signal<String>,
    /// The one-line headline of what is about to happen.
    #[prop(into)]
    warning: Signal<String>,
    #[prop(into)] effects: Signal<Vec<String>>,
    #[prop(into)] acknowledgement: Signal<String>,
    #[prop(into)] confirm_label: Signal<String>,
    #[prop(into)] working_label: Signal<String>,
    #[prop(into)] cancel_label: Signal<String>,
    #[prop(into)] on_confirm: AsyncCallback,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let title_id = use_id();
    let warning_id = use_id();
    let acknowledged = RwSignal::new(false);
    let working = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    Effect::new(move |_| {
        let open = open.get();
        let Some(dialog) = dialog.get() else { return };
        if open && !dialog.open() {
            // Fails only for a dialog that is not on the page.
            let _ = dialog.show_modal();
        } else if !open && dialog.open() {
            dialog.close();
        }
    });

    let close = move || {
        if let Some(dialog) = dialog.get_untracked() {
            dialog.close();
        }
    };
    let reset = move |_| {
        acknowledged.set(false);
        error.set(None);
        on_close.run(());
    };
    let confirm = move |_| {
        if working.get_untracked() {
            return;
        }
        working.set(true);
        error.set(None);
        let pending = on_confirm.run();
        spawn_local(async move {
            // The dialog may be gone by now, and its signals with it: hence the `try_` forms.
            match pending.await {
                Ok(()) => {
                    if let Some(dialog) = dialog.try_get_untracked().flatten() {
                        dialog.close();
                    }
                }
                Err(message) => drop(error.try_set(Some(message))),
            }
            working.try_set(false);
        });
    };
    let on_cancel = move |event: Event| {
        if working.get_untracked() {
            event.prevent_default();
        }
    };
    let list = move || {
        let effects = effects.get().into_iter();
        effects
            .map(|effect| view! { <li>{effect}</li> })
            .collect_view()
    };
    let alert = move || {
        error
            .get()
            .filter(|message| !message.is_empty())
            .map(|message| {
                view! {
                    <p role="alert" class="text-sm text-destructive">
                        {message}
                    </p>
                }
            })
    };
    let action_label = move || {
        if working.get() {
            working_label.get()
        } else {
            confirm_label.get()
        }
    };
    view! {
        <dialog
            node_ref=dialog
            class=DIALOG_CLASS
            aria-labelledby=title_id
            aria-describedby=warning_id
            on:close=reset
            on:cancel=on_cancel
        >
            <div class=BODY_CLASS>
                <div class="flex items-center gap-2 text-destructive">
                    <Icon icon=&icons::TRIANGLE_ALERT size=ICON_SIZE />
                    <h2 id=title_id class="text-base font-semibold text-foreground">
                        {title}
                    </h2>
                </div>
                <p id=warning_id class="font-medium">
                    {warning}
                </p>
                <ul class="list-disc space-y-1 pl-5 text-sm text-muted-foreground">{list}</ul>
                <label class="flex items-center gap-2 text-sm">
                    <input
                        type="checkbox"
                        prop:checked=acknowledged
                        disabled=working
                        on:change=controlled_checkbox(
                            acknowledged.into(),
                            Callback::new(move |checked| acknowledged.set(checked)),
                        )
                    />
                    {acknowledgement}
                </label>
                {alert}
            </div>
            <div class=FOOTER_CLASS>
                <Button disabled=working on:click=move |_| close()>
                    {cancel_label}
                </Button>
                <Button
                    variant=ButtonVariant::Destructive
                    disabled=move || !acknowledged.get()
                    attr:aria-disabled=move || aria(working.get())
                    class=move || if working.get() { WORKING_CLASS } else { "" }
                    on:click=confirm
                >
                    {action_label}
                </Button>
                <span role="status" class="sr-only">
                    {move || working.get().then(|| working_label.get())}
                </span>
            </div>
        </dialog>
    }
}
