use super::config::{BUSY_CLASS, BUTTONS_CLASS, ERROR_CLASS, ROOT_CLASS};
use crate::client::post_json;
use crate::components::button::Button;
use crate::components::page_header::restore_focus_to_heading;
use crate::dom::{Guard, aria, next_frame};
use crate::stores::open_reauth;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::cn;
use oi_core::copy::accounts::{RECONNECT, RECONNECTING, SIGN_IN_AGAIN};
use oi_core::storage::config::storage_api;
use oi_core::storage::types::AccountScoped;

/// The two ways to fix a broken account: retry its saved login, or sign in to it again.
#[component]
pub fn AccountActions(
    #[prop(into)] steam_id: Signal<String>,
    #[prop(optional, into)] class: Signal<String>,
) -> impl IntoView {
    let retrying = RwSignal::new(false);
    let failure = RwSignal::new(None::<String>);
    let reconnect_started = StoredValue::new(false);
    on_cleanup(move || {
        // A successful reconnect can replace this whole card before its request resolves.
        if reconnect_started.try_get_value().unwrap_or(false) {
            next_frame(|| restore_focus_to_heading(None)).forever();
        }
    });

    let reconnect = move |_| {
        if retrying.get_untracked() {
            return;
        }
        reconnect_started.set_value(true);
        retrying.set(true);
        failure.set(None);
        let body = AccountScoped {
            account_id: steam_id.get_untracked(),
        };
        spawn_local(async move {
            // The card may be gone by now, and its signals with it: hence the `try_` forms.
            if let Err(error) = post_json(storage_api::ACCOUNT_RECONNECT, &body).await {
                reconnect_started.try_set_value(false);
                failure.try_set(Some(error.to_string()));
            }
            retrying.try_set(false);
        });
    };
    let alert = move || {
        let message = failure.get().filter(|message| !message.is_empty());
        message.map(|message| {
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {message}
                </p>
            }
        })
    };
    view! {
        <div class=move || cn!(ROOT_CLASS, class.get())>
            <div class=BUTTONS_CLASS>
                <Button
                    small=true
                    attr:aria-disabled=move || aria(retrying.get())
                    class=move || if retrying.get() { BUSY_CLASS } else { "" }
                    on:click=reconnect
                >
                    {move || if retrying.get() { RECONNECTING } else { RECONNECT }}
                </Button>
                <span role="status" class="sr-only">
                    {move || retrying.get().then_some(RECONNECTING)}
                </span>
                <Button small=true on:click=move |_| open_reauth(&steam_id.read_untracked())>
                    {SIGN_IN_AGAIN}
                </Button>
            </div>
            {alert}
        </div>
    }
}
