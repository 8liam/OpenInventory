//! Ports the tests of the sign-in card, its dialog and the banner about how it went.

use super::samples::{alpha, bravo, connecting, dialog, login_failed, selected};
use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B, app_snapshot};
use crate::support::{
    FakeApi, Reply, button, click, exists, find, focused, mount, named, settle, shows_text,
    text_of, until,
};
use leptos::prelude::*;
use oi_core::storage::types::{AppSnapshot, AuthState, LoginResult};
use oi_web::components::add_account_dialog::AddAccountDialog;
use oi_web::components::login_card::LoginCard;
use oi_web::components::login_outcome::LoginOutcome;
use oi_web::components::sign_in_screen::SignInScreen;
use oi_web::stores::{
    SignInOutcome, finish_sign_in, open_add_account, open_reauth, select_account,
};
use serde_json::json;
use std::ops::Deref;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

fn code() -> AuthState {
    AuthState::QrPending {
        qr_svg: "<svg id=\"code\"></svg>".to_owned(),
    }
}

async fn card(login: RwSignal<AuthState>) -> impl Deref<Target = HtmlElement> {
    mount(move || {
        view! { <LoginCard login=login title="Title" body="Body text" button_label="Show it" /> }
    })
    .await
}

#[wasm_bindgen_test]
async fn the_card_starts_a_sign_in() {
    let api = FakeApi::install();
    let host = card(RwSignal::new(AuthState::SignedOut)).await;
    assert_eq!(text_of(&find(&host, "h2")), "Title");
    assert!(shows_text(&host, "Body text"));
    click(&button(&host, "Show it")).await;
    assert_eq!(api.calls()[0].path, "/api/accounts/login");
    assert_eq!(api.calls()[0].method, "POST");

    api.respond("/api/accounts/login", |_| {
        Reply::status(500, json!({ "error": "no steam" }))
    });
    click(&button(&host, "Show it")).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "no steam");
}

#[wasm_bindgen_test]
async fn focus_moves_along_with_the_steps_of_a_sign_in() {
    let _api = FakeApi::install();
    let login = RwSignal::new(AuthState::SignedOut);
    let host = card(login).await;
    button(&host, "Show it").focus().unwrap();

    login.set(code());
    settle().await;
    let picture = find(&host, "[role=img]");
    assert!(exists(&picture, "#code"));
    assert!(shows_text(&host, "Waiting for approval in the Steam app…"));
    assert!(!exists(&host, "button"));
    assert_eq!(focused(), Some(picture));

    login.set(connecting("Logging in"));
    settle().await;
    assert_eq!(text_of(&focused().unwrap()), "Logging in");

    login.set(login_failed());
    settle().await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "Login failed");
    assert_eq!(focused(), Some(button(&host, "Show a new QR code")));
}

#[wasm_bindgen_test]
async fn the_sign_in_screen_is_a_page_of_its_own() {
    let host = mount(|| view! { <SignInScreen login=AuthState::SignedOut /> }).await;
    assert_eq!(text_of(&find(&host, "h1")), "Connect your Steam account");
    button(&host, "Show QR code");
    assert!(shows_text(
        &host,
        "If CS2 is running on another device, OpenInventory waits until it closes."
    ));
}

fn with_login(login: AuthState) -> AppSnapshot {
    AppSnapshot {
        login,
        ..app_snapshot([alpha()])
    }
}

async fn mount_dialog() -> impl Deref<Target = HtmlElement> {
    mount(|| {
        view! {
            <button id="opener">"opener"</button>
            <AddAccountDialog />
        }
    })
    .await
}

#[wasm_bindgen_test]
async fn the_dialog_opens_to_add_an_account_and_cancel_closes_it() {
    let api = FakeApi::install();
    let host = mount_dialog().await;
    api.push(&app_snapshot([alpha()])).await;
    assert!(!exists(&host, "dialog[open]"));
    let opener = find(&host, "#opener");
    opener.focus().unwrap();

    open_add_account();
    settle().await;
    named(&host, "dialog:modal", "Add a Steam account");
    button(&host, "Show QR code");
    click(&button(&host, "Cancel")).await;
    assert!(!dialog().open);
    until(|| !exists(&host, "dialog[open]")).await;
    assert_eq!(focused(), Some(opener));
    // No sign-in was under way, so there is nothing to call off.
    assert!(api.calls().is_empty());
}

#[wasm_bindgen_test]
async fn the_dialog_names_the_account_being_signed_in_again() {
    let api = FakeApi::install();
    let host = mount_dialog().await;
    api.push(&app_snapshot([alpha()])).await;
    open_reauth(STEAM_ID_A);
    settle().await;
    named(&host, "dialog:modal", "Sign in to Alpha again");
}

#[wasm_bindgen_test]
async fn cancelling_a_started_or_failed_sign_in_calls_it_off_on_the_server() {
    for login in [code(), login_failed()] {
        let api = FakeApi::install();
        let host = mount_dialog().await;
        api.push(&with_login(login)).await;
        open_reauth(STEAM_ID_A);
        settle().await;
        click(&button(&host, "Cancel")).await;
        until(|| !api.calls().is_empty()).await;
        settle().await;
        // Closing the element reports itself too, and must not call it off twice.
        assert_eq!(api.calls_to("/api/accounts/login/cancel").len(), 1);
    }
}

#[wasm_bindgen_test]
async fn a_finished_sign_in_closes_the_dialog_and_is_remembered() {
    let api = FakeApi::install();
    let host = mount_dialog().await;
    let finished = |sequence, steam_id: &str| AppSnapshot {
        last_login: Some(LoginResult {
            sequence,
            steam_id: steam_id.to_owned(),
            added: true,
        }),
        ..app_snapshot([alpha(), bravo()])
    };
    // One that finished before the dialog opened is not this dialog's.
    api.push(&finished(1, STEAM_ID_A)).await;
    open_add_account();
    settle().await;
    assert!(dialog().open);

    api.push(&finished(2, STEAM_ID_B)).await;
    settle().await;
    let state = dialog();
    assert!(!state.open);
    assert!(!exists(&host, "dialog[open]"));
    let outcome = SignInOutcome {
        steam_id: STEAM_ID_B.to_owned(),
        added: true,
        target: None,
    };
    assert_eq!(state.outcome, Some(outcome));
    assert!(api.calls().is_empty());
}

async fn outcome_banner(api: &FakeApi) -> impl Deref<Target = HtmlElement> + use<> {
    select_account(STEAM_ID_A);
    let host = mount(|| view! { <LoginOutcome /> }).await;
    api.push(&app_snapshot([alpha(), bravo()])).await;
    host
}

fn said(host: &HtmlElement) -> String {
    text_of(&find(host, "[role=status]"))
}

#[wasm_bindgen_test]
async fn an_added_account_is_announced_and_can_be_viewed() {
    let api = FakeApi::install();
    let host = outcome_banner(&api).await;
    assert_eq!(said(&host), "");
    assert!(!exists(&host, "[role=group]"));

    finish_sign_in(STEAM_ID_B.to_owned(), true);
    settle().await;
    assert_eq!(said(&host), "Added Bravo.");
    named(&host, "[role=group]", "Added Bravo.");
    click(&button(&host, "View Bravo")).await;
    assert_eq!(selected().as_deref(), Some(STEAM_ID_B));
    assert_eq!(dialog().outcome, None);
    assert!(!exists(&host, "[role=group]"));
}

#[wasm_bindgen_test]
async fn an_account_signed_in_again_is_announced_and_dismissed() {
    let api = FakeApi::install();
    let host = outcome_banner(&api).await;
    open_reauth(STEAM_ID_A);
    finish_sign_in(STEAM_ID_A.to_owned(), false);
    settle().await;
    assert_eq!(said(&host), "Signed in to Alpha again.");
    // It is on screen already.
    assert!(!shows_text(&host, "View Alpha"));
    click(&button(&host, "Dismiss")).await;
    assert_eq!(dialog().outcome, None);
}

#[wasm_bindgen_test]
async fn signing_in_to_the_wrong_account_is_a_warning() {
    let api = FakeApi::install();
    let host = outcome_banner(&api).await;
    open_reauth(STEAM_ID_A);
    finish_sign_in(STEAM_ID_B.to_owned(), false);
    settle().await;
    assert_eq!(
        said(&host),
        "Signed in as Bravo, not Alpha. Sign in again from Alpha's Steam app to reconnect it."
    );
}
