use super::config::{BODY_CLASS, CANCEL_CLASS, CANCELLABLE_STATUSES, DIALOG_CLASS};
use crate::client::{post_json, use_app_snapshot};
use crate::components::button::{Button, ButtonVariant};
use crate::components::login_card::LoginCard;
use crate::components::login_outcome::BANNER_ID;
use crate::components::page_header::HEADING_ID;
use crate::dom::{after_render, element_by_id, restore_lost_focus, use_id};
use crate::stores::{close_sign_in_dialog, finish_sign_in, use_sign_in_dialog};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::{ADD_BODY, ADD_TITLE, CANCEL, reauth_body, reauth_title};
use oi_core::copy::sign_in::BUTTON;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::LoginResult;
use serde_json::json;
use std::ops::Deref;
use web_sys::HtmlDialogElement;

/// The QR sign-in, either to add an account or to sign an existing one in again.
/// Closes itself once the server reports the sign-in finished; the outcome is announced outside.
#[component]
pub fn AddAccountDialog() -> impl IntoView {
    let snapshot = use_app_snapshot();
    let state = use_sign_in_dialog();
    let element = NodeRef::<html::Dialog>::new();
    let open = Memo::new(move |_| state.read().open);
    let login = Memo::new(move |_| snapshot.read().login.clone());
    let last_login = Memo::new(move |_| snapshot.read().last_login.clone());
    let heading_id = use_id();
    let body_id = use_id();
    follow_store(open, last_login, element);

    // Closing mid sign-in also abandons it, or it would sit on Steam's QR session until it times
    // out. A failed one is cleared too, or its error would show under the next account's dialog.
    let dismiss = move || {
        if !open.get_untracked() {
            return;
        }
        close_sign_in_dialog();
        if CANCELLABLE_STATUSES.contains(&login.read_untracked().status()) {
            spawn_local(async {
                // Nothing to show it in: the dialog is closed.
                let _ = post_json(storage_api::ACCOUNT_LOGIN_CANCEL, &json!({})).await;
            });
        }
    };
    // The account being signed in again, or nothing when one is being added.
    let name = Memo::new(move |_| {
        let state = state.read();
        let target = state.target.as_deref()?;
        let snapshot = snapshot.read();
        let mut accounts = snapshot.accounts.iter();
        let account = accounts.find(|account| account.account.steam_id == target)?;
        Some(account_name(account).to_owned()).filter(|name| !name.is_empty())
    });
    let title = move || match name.get() {
        Some(name) => reauth_title(&name),
        None => ADD_TITLE.to_owned(),
    };
    let body = move || match name.get() {
        Some(name) => reauth_body(&name),
        None => ADD_BODY.to_owned(),
    };
    view! {
        <dialog
            node_ref=element
            class=DIALOG_CLASS
            aria-labelledby=heading_id
            aria-describedby=body_id
            on:close=move |_| dismiss()
        >
            <div class=BODY_CLASS>
                <LoginCard
                    login=login
                    unframed=true
                    heading_id=heading_id
                    body_id=body_id
                    title=Signal::derive(title)
                    body=Signal::derive(body)
                    button_label=BUTTON
                />
                <Button
                    variant=ButtonVariant::Ghost
                    class=CANCEL_CLASS
                    on:click=move |_| dismiss()
                >
                    {CANCEL}
                </Button>
            </div>
        </dialog>
    }
}

/// Opens and closes the element with the store, and closes the store when a sign-in finishes.
fn follow_store(
    open: Memo<bool>,
    last_login: Memo<Option<LoginResult>>,
    element: NodeRef<html::Dialog>,
) {
    // The sign-in that had finished when the dialog opened; a different one is this dialog's.
    let sequence_at_open = StoredValue::new(None::<u64>);
    Effect::new(move |_| {
        let open = open.get();
        let last_login = last_login.get();
        let Some(element) = element.get() else { return };
        let sequence = last_login.as_ref().map(|login| login.sequence);
        if open && !element.open() {
            sequence_at_open.set_value(sequence);
            // Fails only for a dialog that is not on the page.
            let _ = element.show_modal();
        }
        if !open && element.open() {
            close(&element);
        }
        // A sequence change while open is the sign-in finishing, not a reopen.
        let finished = last_login.filter(|_| open && sequence != sequence_at_open.get_value());
        if let Some(login) = finished {
            finish_sign_in(login.steam_id, login.added);
        }
    });
}

/// Closing returns focus to the opener; when that is gone (a re-auth's "Sign in again" vanishes
/// once the account is fixed), the outcome it produced, or the page, takes it.
fn close(element: &HtmlDialogElement) {
    element.close();
    let element = element.clone();
    after_render(move || {
        let target = element_by_id(BANNER_ID).or_else(|| element_by_id(HEADING_ID));
        restore_lost_focus(target.as_ref(), Some(element.deref()));
    });
}
