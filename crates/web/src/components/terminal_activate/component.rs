use super::config::LINK_CLASS;
use crate::client::{post_json, use_app_snapshot};
use crate::components::button::Button;
use crate::components::danger_dialog::DangerDialog;
use leptos::prelude::*;
use oi_core::accounts::account_names::account_name;
use oi_core::copy::terminal as copy;
use oi_core::storage::config::storage_api::ACTIVATE_TERMINAL;
use oi_core::storage::types::ActivateTerminalRequest;

/// What opens the confirmation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivateTrigger {
    /// A compact link inside a table row.
    #[default]
    Link,
    /// A full button, where there is room for one.
    Button,
}

/// Activating a Terminal is irreversible, so it sits behind an explicit confirmation.
#[component]
pub fn TerminalActivate(
    #[prop(into)] item_id: Signal<String>,
    #[prop(into)] account_id: Signal<String>,
    #[prop(into)] name: Signal<String>,
    #[prop(optional)] trigger: ActivateTrigger,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let snapshot = use_app_snapshot();
    let title = Signal::derive(move || {
        let snapshot = snapshot.read();
        let accounts = &snapshot.accounts;
        // Activation can start from the all-accounts item list, so name the account when there
        // is a choice.
        let account = accounts
            .iter()
            .find(|account| accounts.len() > 1 && account.account.steam_id == *account_id.read());
        match account {
            Some(account) => copy::confirm_title_for(&name.read(), account_name(account)),
            None => copy::confirm_title(&name.read()),
        }
    });
    let activate = move || {
        let request = ActivateTerminalRequest {
            account_id: account_id.get_untracked(),
            id: item_id.get_untracked(),
        };
        async move { Ok(post_json(ACTIVATE_TERMINAL, &request).await?) }
    };
    let ask = move |_| open.set(true);
    let trigger = match trigger {
        ActivateTrigger::Button => {
            view! { <Button on:click=ask>{copy::ACTIVATE}</Button> }.into_any()
        }
        ActivateTrigger::Link => view! {
            <button type="button" on:click=ask class=LINK_CLASS>
                {copy::ACTIVATE}
            </button>
        }
        .into_any(),
    };
    view! {
        {trigger}
        <DangerDialog
            open=open
            title=title
            warning=copy::CONFIRM_WARNING
            effects=copy::CONFIRM_EFFECTS.map(str::to_owned).to_vec()
            acknowledgement=copy::CONFIRM_CHECKBOX
            confirm_label=copy::CONFIRM_BUTTON
            working_label=copy::WORKING
            cancel_label=copy::CANCEL
            on_confirm=activate
            on_close=move |()| open.set(false)
        />
    }
}
