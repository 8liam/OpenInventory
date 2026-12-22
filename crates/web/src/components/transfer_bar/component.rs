use super::config::{
    BACK, CLEAR, CLEAR_CLASS, CONFIRM_BUTTON, CONFIRM_BUTTONS_CLASS, CONFIRM_CLASS, COUNT_CLASS,
    DESTINATION, DESTINATION_CLASS, DESTINATION_LABEL_CLASS, ERROR_CLASS, LINE_CLASS, MOVE,
    MOVE_CLASS, NO_DESTINATION, NOTE_CLASS, PICKER_CLASS, REGION_LABEL, ROOT_CLASS, SELECT_CLASS,
    VIA_INVENTORY, confirm, selected_label,
};
use super::destination::{Origin, is_open, location_name};
use crate::client::post_json;
use crate::components::button::{Button, ButtonVariant};
use crate::components::item_note_editor::ItemNoteEditor;
use crate::components::select::Select;
use crate::components::transfer_status::focus_transfer_status;
use crate::dom::{after_render, focus, restore_lost_focus};
use crate::view::shown;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::config::storage_api::TRANSFER;
use oi_core::storage::types::{StorageUnit, TransferRequest};
use std::sync::Arc;

/// What can be done with the selected items: move them, or note something on a single one. A move
/// has to be confirmed.
#[component]
pub fn TransferBar(
    /// The selected items; they may span locations, which disables moving.
    #[prop(into)]
    selected: Signal<Vec<Arc<ListedItem>>>,
    /// Units of the account the selected items belong to.
    #[prop(into)]
    units: Signal<Vec<StorageUnit>>,
    /// Shown beside the count so it is clear which account the move acts on; left out for a single
    /// account.
    #[prop(optional, into)]
    account_name: MaybeProp<String>,
    #[prop(into)] busy: Signal<bool>,
    #[prop(into)] on_clear: Callback<()>,
) -> impl IntoView {
    let destination = RwSignal::new(NO_DESTINATION.to_owned());
    let confirming = RwSignal::new(false);
    let submitting = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let move_button = NodeRef::<html::Button>::new();
    let confirm_button = NodeRef::<html::Button>::new();

    let count = Memo::new(move |_| selected.read().len());
    let origin = Memo::new(move |_| Origin::of(&selected.read()));
    let options = Memo::new(move |_| origin.read().destinations(&units.read(), count.get()));
    let blocker = Memo::new(move |_| origin.read().blocker(count.get(), busy.get()));
    let blocked = Memo::new(move |_| blocker.read().is_some());
    let open = Memo::new(move |_| is_open(&destination.read(), &options.read()));

    // A move is chosen for one account and source, so a different selection starts it over.
    Effect::new(move |before: Option<Origin>| {
        let origin = origin.get();
        if before.is_some_and(|before| before != origin) {
            destination.set(NO_DESTINATION.to_owned());
            confirming.set(false);
            error.set(None);
        }
        origin
    });
    // So does a destination that filled up or went away.
    Effect::new(move |_| {
        if !open.get() && !submitting.get() && confirming.get_untracked() {
            confirming.set(false);
        }
    });
    // Move and Confirm swap places, so hand focus from one to the other instead of dropping it.
    Effect::new(move |was: Option<bool>| {
        let is = confirming.get();
        if was.is_some_and(|was| was != is) {
            after_render(move || {
                let button = if is { confirm_button } else { move_button };
                let button = button.try_get_untracked().flatten();
                match button {
                    Some(button) if is => focus(&button),
                    button => restore_lost_focus(button.as_deref().map(AsRef::as_ref), None),
                }
            });
        }
        is
    });

    let submit = move |_| {
        let Origin {
            account_id: Some(account_id),
            from: Some(from),
        } = origin.get_untracked()
        else {
            return;
        };
        if submitting.get_untracked() || !open.get_untracked() {
            return;
        }
        let items = selected.read_untracked();
        let request = TransferRequest {
            account_id,
            from,
            to: destination.get_untracked(),
            item_ids: items.iter().map(|item| item.id.clone()).collect(),
        };
        submitting.set(true);
        error.set(None);
        spawn_local(async move {
            let outcome = post_json(TRANSFER, &request).await;
            // The page may be gone by now, and its signals with it: hence the `try_` forms.
            match outcome {
                Ok(()) => {
                    // This bar goes away with the selection; the running transfer's status takes
                    // focus first.
                    focus_transfer_status();
                    confirming.try_set(false);
                    destination.try_set(NO_DESTINATION.to_owned());
                    on_clear.try_run(());
                }
                Err(failure) => drop(error.try_set(Some(failure.to_string()))),
            }
            submitting.try_set(false);
        });
    };

    let account =
        move || shown(account_name).map(|name| view! { <span class=NOTE_CLASS>{name}</span> });
    let picker = move || {
        (!confirming.get()).then(|| {
            view! {
                <div class=PICKER_CLASS>
                    <div class=DESTINATION_CLASS>
                        <span class=DESTINATION_LABEL_CLASS>{DESTINATION}</span>
                        <Select
                            value=destination
                            aria_label=DESTINATION
                            disabled=blocked
                            class=SELECT_CLASS
                            options=options
                            on_change=move |id| destination.set(id)
                        />
                    </div>
                    <Button
                        node_ref=move_button
                        variant=ButtonVariant::Primary
                        class=MOVE_CLASS
                        disabled=move || blocked.get() || !open.get()
                        on:click=move |_| confirming.set(true)
                    >
                        {MOVE}
                    </Button>
                </div>
            }
        })
    };
    let noted = Memo::new(move |_| match &**selected.read() {
        [item] => Some((item.account_id.clone(), item.id.clone())),
        _ => None,
    });
    let note = Memo::new(move |_| selected.read().first().and_then(|item| item.note.clone()));
    let note_editor = move || {
        noted.get().map(|(account_id, item_id)| {
            view! { <ItemNoteEditor account_id=account_id item_id=item_id note=note /> }
        })
    };
    let blocker = move || {
        let blocker = blocker.get();
        blocker.map(|blocker| view! { <p class=NOTE_CLASS>{blocker}</p> })
    };
    let question = move || {
        let units = units.read();
        let from = origin.read().from.clone().unwrap_or_default();
        confirm(
            count.get(),
            &location_name(&from, &units),
            &location_name(&destination.read(), &units),
        )
    };
    let via_inventory = move || {
        let passes = origin.read().passes_inventory(&destination.read());
        passes.then(|| view! { <p class=NOTE_CLASS>{VIA_INVENTORY}</p> })
    };
    let has_source = Memo::new(move |_| origin.read().from.is_some());
    let confirmation = move || {
        (confirming.get() && has_source.get()).then(|| {
            view! {
                <div class=CONFIRM_CLASS>
                    <p>{question}</p>
                    {via_inventory}
                    <div class=CONFIRM_BUTTONS_CLASS>
                        <Button
                            node_ref=confirm_button
                            variant=ButtonVariant::Primary
                            disabled=submitting
                            on:click=submit
                        >
                            {CONFIRM_BUTTON}
                        </Button>
                        <Button disabled=submitting on:click=move |_| confirming.set(false)>
                            {BACK}
                        </Button>
                    </div>
                </div>
            }
        })
    };
    let failure = move || {
        let error = error.get().filter(|error| !error.is_empty());
        error.map(|error| {
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {error}
                </p>
            }
        })
    };
    view! {
        <div class=ROOT_CLASS role="region" aria-label=REGION_LABEL>
            <div class=LINE_CLASS>
                <span class=COUNT_CLASS>{move || selected_label(count.get())}</span>
                {account}
                <button type="button" on:click=move |_| on_clear.run(()) class=CLEAR_CLASS>
                    {CLEAR}
                </button>
                {picker}
            </div>
            {note_editor}
            {blocker}
            {confirmation}
            {failure}
        </div>
    }
}
