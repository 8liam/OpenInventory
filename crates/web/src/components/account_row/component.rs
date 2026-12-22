use super::config::{
    CONTROLS_CLASS, ERROR_CLASS, HEAD_CLASS, IDENTITY_CLASS, LABEL_SELECT_WIDTH, NO_LABEL_ID,
    PROBLEM_CLASS, PROBLEM_TEXT_CLASS, ROW_CLASS, SAVING_CLASS, STATUS_CLASS,
};
use crate::client::post_json;
use crate::components::account_actions::AccountActions;
use crate::components::account_name::AccountName;
use crate::components::account_status_dot::AccountStatusDot;
use crate::components::button::{Button, ButtonVariant};
use crate::components::danger_dialog::DangerDialog;
use crate::components::select::{Select, SelectOption};
use crate::dom::aria;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::accounts::account_names::{account_name, auth_status_text, label_text};
use oi_core::accounts::types::AccountLabel;
use oi_core::copy::accounts as copy;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AccountScoped, AccountState, AuthStatus};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetLabelRequest {
    account_id: String,
    label: Option<AccountLabel>,
}

fn label_options() -> Vec<SelectOption> {
    let labels = AccountLabel::ALL.iter();
    std::iter::once((NO_LABEL_ID, copy::UNLABELLED))
        .chain(labels.map(|label| (label.as_str(), label_text(*label))))
        .map(|(id, label)| SelectOption {
            id: id.to_owned(),
            label: label.to_owned(),
            ..SelectOption::default()
        })
        .collect()
}

/// One tracked account in settings: its status, how to fix it, its label, and removing it.
#[component]
pub fn AccountRow(
    #[prop(into)] account: Signal<AccountState>,
    /// Called with the account's id once it is gone, so the list can move focus off the vanished
    /// row. The row may be gone by then too, so the callback has to belong to the list.
    #[prop(into)]
    on_removed: Callback<String>,
) -> impl IntoView {
    let removing = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let name = Memo::new(move |_| account_name(&account.read()).to_owned());
    let steam_id = Memo::new(move |_| account.read().account.steam_id.clone());
    let status = Memo::new(move |_| account.read().snapshot.auth.status());
    let label = Memo::new(move |_| {
        let label = account.read().account.label;
        label.map_or(NO_LABEL_ID, AccountLabel::as_str).to_owned()
    });

    let set_label = move |id: String| {
        // The select stays enabled while saving, so it keeps focus; a change mid-save is ignored.
        if saving.get_untracked() {
            return;
        }
        error.set(None);
        saving.set(true);
        let body = SetLabelRequest {
            account_id: steam_id.get_untracked(),
            label: AccountLabel::parse(&id),
        };
        spawn_local(async move {
            if let Err(failure) = post_json(storage_api::ACCOUNT_LABEL, &body).await {
                error.try_set(Some(failure.to_string()));
            }
            saving.try_set(false);
        });
    };
    let remove = move || {
        let account_id = steam_id.get_untracked();
        async move {
            let body = AccountScoped { account_id };
            post_json(storage_api::ACCOUNT_REMOVE, &body).await?;
            on_removed.try_run(body.account_id);
            Ok(())
        }
    };
    let failed = Memo::new(move |_| status.get() == AuthStatus::Error);
    let problem = move || {
        let message = move || {
            let account = account.read();
            account.snapshot.auth.error_message().map(str::to_owned)
        };
        failed.get().then(|| {
            view! {
                <div class=PROBLEM_CLASS>
                    <p class=PROBLEM_TEXT_CLASS>{message}</p>
                    <AccountActions steam_id=steam_id />
                </div>
            }
        })
    };
    let alert = move || {
        let message = error.get().filter(|message| !message.is_empty());
        message.map(|message| {
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {message}
                </p>
            }
        })
    };
    view! {
        <li class=ROW_CLASS>
            <div class=HEAD_CLASS>
                <div class=IDENTITY_CLASS>
                    <AccountStatusDot status=status decorative=true />
                    <AccountName name=name />
                    <span class=STATUS_CLASS>{move || auth_status_text(status.get())}</span>
                </div>
                <div class=CONTROLS_CLASS aria-busy=move || aria(saving.get())>
                    <span role="status" class=SAVING_CLASS>
                        {move || saving.get().then_some(copy::LABEL_SAVING)}
                    </span>
                    <Select
                        value=label
                        aria_label=Signal::derive(move || copy::label_aria(&name.read()))
                        class=LABEL_SELECT_WIDTH
                        options=label_options()
                        on_change=set_label
                    />
                    <Button
                        small=true
                        variant=ButtonVariant::DestructiveOutline
                        attr:aria-label=move || copy::remove_aria(&name.read())
                        on:click=move |_| removing.set(true)
                    >
                        {copy::REMOVE}
                    </Button>
                </div>
            </div>
            {problem}
            {alert}
            <DangerDialog
                open=removing
                title=Signal::derive(move || copy::remove_title(&name.read()))
                warning=copy::REMOVE_WARNING
                effects=copy::REMOVE_EFFECTS.map(str::to_owned).to_vec()
                acknowledgement=copy::REMOVE_CHECKBOX
                confirm_label=copy::REMOVE_CONFIRM
                working_label=copy::REMOVE_WORKING
                cancel_label=copy::CANCEL
                on_confirm=remove
                on_close=move |()| removing.set(false)
            />
        </li>
    }
}
