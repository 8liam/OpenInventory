//! Every case of `tools/goldens/shell.cases.tsx`, drawn by the Rust components.

use super::samples::{
    account, alpha, bravo, connecting, login_failed, sync_failed, with_auth, with_transfer,
};
use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B, app_snapshot, storage_snapshot};
use crate::support::{FakeApi, Golden, click, find, go_to, mount, mount_at, settle};
use leptos::prelude::*;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::accounts::types::{Account, AccountLabel};
use oi_core::storage::types::{
    AccountState, AppSnapshot, AuthState, AuthStatus, PlanProgress, TransferFailure, TransferState,
};
use oi_web::app::App;
use oi_web::components::account_actions::AccountActions;
use oi_web::components::account_gate::AccountGate;
use oi_web::components::account_row::AccountRow;
use oi_web::components::account_status::AccountStatus;
use oi_web::components::account_status_dot::AccountStatusDot;
use oi_web::components::account_switcher::AccountSwitcher;
use oi_web::components::add_account_dialog::AddAccountDialog;
use oi_web::components::app_shell_skeleton::AppShellSkeleton;
use oi_web::components::connection_problem::{ConnectionProblem, Problem};
use oi_web::components::login_card::LoginCard;
use oi_web::components::login_outcome::LoginOutcome;
use oi_web::components::root_error::RootError;
use oi_web::components::sign_in_screen::SignInScreen;
use oi_web::components::sync_error::SyncError;
use oi_web::components::transfer_status::TransferStatus;
use oi_web::stores::{finish_sign_in, open_add_account, open_reauth, select_account};
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/shell.json");

/// Mounts a view and compares it with the case of the same name.
macro_rules! same_dom {
    ($name:literal, $($view:tt)*) => {{
        let host = mount(|| view! { $($view)* }).await;
        Golden::new(GOLDEN).assert($name, &host);
    }};
}

/// The same with these accounts live.
macro_rules! same_live_dom {
    ($name:literal, $accounts:expr, $($view:tt)*) => {{
        let api = FakeApi::install();
        let host = mount(|| view! { $($view)* }).await;
        api.push(&app_snapshot($accounts)).await;
        Golden::new(GOLDEN).assert($name, &host);
    }};
}

#[wasm_bindgen_test]
async fn status_dots() {
    same_dom!("dot with hidden text", <AccountStatusDot status=AuthStatus::Error />);
    same_dom!("dot with text", <AccountStatusDot status=AuthStatus::Connecting show_text=true />);
    same_dom!(
        "dot with its own text",
        <AccountStatusDot status=AuthStatus::Idle text="3 accounts" show_text=true />
    );
    same_dom!("dot alone", <AccountStatusDot status=AuthStatus::Ready decorative=true />);
}

#[wasm_bindgen_test]
async fn whole_screens() {
    same_dom!("shell skeleton", <AppShellSkeleton />);
    same_dom!("problem disconnected", <ConnectionProblem reason=Problem::Disconnected />);
    same_dom!("problem incompatible", <ConnectionProblem reason=Problem::Incompatible />);
    same_dom!("root error", <RootError detail="kaput" />);
    same_dom!("root error without a detail", <RootError detail="" />);
    same_dom!("sign in screen", <SignInScreen login=AuthState::SignedOut />);
}

#[wasm_bindgen_test]
async fn login_cards() {
    let code = AuthState::QrPending {
        qr_svg: "<svg></svg>".to_owned(),
    };
    for (name, login) in [
        ("login signed out", AuthState::SignedOut),
        ("login with a code", code),
        ("login connecting", connecting("Logging in")),
        ("login failed", login_failed()),
    ] {
        let host = mount(move || {
            view! { <LoginCard login=login title="Title" body="Body text" button_label="Show it" /> }
        })
        .await;
        Golden::new(GOLDEN).assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn accounts() {
    same_dom!("account actions", <AccountActions steam_id=STEAM_ID_A />);
    same_dom!("account status failed", <AccountStatus account=with_auth(alpha(), login_failed()) />);
    same_dom!(
        "account status connecting",
        <AccountStatus account=with_auth(alpha(), connecting("Logging on")) />
    );
    same_dom!("account status idle", <AccountStatus account=with_auth(alpha(), AuthState::Idle) />);
    same_dom!("account row", <AccountRow account=alpha() on_removed=Callback::new(|_| ()) />);
    let labelled = labelled(with_auth(alpha(), login_failed()), AccountLabel::Trade);
    let host =
        mount(|| view! { <AccountRow account=labelled on_removed=Callback::new(|_| ()) /> }).await;
    Golden::new(GOLDEN).assert("account row failed", &host);
}

fn labelled(state: AccountState, label: AccountLabel) -> AccountState {
    let account = Account {
        label: Some(label),
        ..state.account
    };
    AccountState { account, ..state }
}

#[wasm_bindgen_test]
async fn sync_errors() {
    same_live_dom!("sync error", [sync_failed(alpha(), false)], <SyncError />);
    same_live_dom!(
        "sync error retrying among accounts",
        [alpha(), sync_failed(bravo(), true)],
        <SyncError />
    );
}

fn running(plan: Option<PlanProgress>) -> TransferState {
    TransferState::Running {
        total: 1200,
        done: 4,
        from_name: "Inventory".to_owned(),
        to_name: "Unit A".to_owned(),
        plan,
    }
}

fn finished(cancelled: bool, failures: u32, plan: Option<PlanProgress>) -> TransferState {
    let failure = |index| TransferFailure {
        item_id: format!("{index}"),
        name: format!("Item {index}"),
        reason: "locked".to_owned(),
    };
    TransferState::Finished {
        total: 10,
        done: 8,
        from_name: "Inventory".to_owned(),
        to_name: "Unit A".to_owned(),
        cancelled,
        failures: (0..failures).map(failure).collect(),
        plan,
    }
}

#[wasm_bindgen_test]
async fn transfers() {
    let plan = |step, steps| Some(PlanProgress { step, steps });
    let of_alpha = |transfer| vec![with_transfer(alpha(), transfer)];
    for (name, accounts) in [
        ("no transfer", of_alpha(TransferState::Idle)),
        ("transfer running", of_alpha(running(None))),
        ("transfer plan running", of_alpha(running(plan(2, 3)))),
        ("transfer cancelled", of_alpha(finished(true, 0, None))),
        ("transfer with failures", of_alpha(finished(false, 6, None))),
        (
            "transfer plan finished among accounts",
            vec![
                with_transfer(alpha(), finished(false, 0, plan(1, 1))),
                with_transfer(bravo(), running(None)),
            ],
        ),
    ] {
        let api = FakeApi::install();
        let host = mount(|| view! { <TransferStatus /> }).await;
        api.push(&app_snapshot(accounts)).await;
        Golden::new(GOLDEN).assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn sign_in_outcomes() {
    for (name, signed_in, added, target) in [
        ("outcome added", STEAM_ID_B, true, None),
        ("outcome reconnected", STEAM_ID_A, false, Some(STEAM_ID_A)),
        ("outcome other account", STEAM_ID_B, false, Some(STEAM_ID_A)),
    ] {
        let api = FakeApi::install();
        select_account(STEAM_ID_A);
        let host = mount(|| view! { <LoginOutcome /> }).await;
        api.push(&app_snapshot([alpha(), bravo()])).await;
        match target {
            Some(target) => open_reauth(target),
            None => open_add_account(),
        }
        finish_sign_in(signed_in.to_owned(), added);
        settle().await;
        Golden::new(GOLDEN).assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn sign_in_dialogs() {
    let api = FakeApi::install();
    let host = mount(|| view! { <AddAccountDialog /> }).await;
    api.push(&app_snapshot([alpha()])).await;
    open_add_account();
    settle().await;
    Golden::new(GOLDEN).assert("add account dialog", &host);

    api.push(&AppSnapshot {
        login: login_failed(),
        ..app_snapshot([alpha()])
    })
    .await;
    open_reauth(STEAM_ID_A);
    settle().await;
    Golden::new(GOLDEN).assert("sign in again dialog", &host);
}

#[wasm_bindgen_test]
async fn switchers() {
    same_live_dom!("switcher with one account", [alpha()], <AccountSwitcher class="px-3" />);

    let api = FakeApi::install();
    let broken_bravo = with_auth(bravo(), login_failed());
    select_account(STEAM_ID_B);
    let host = mount(|| view! { <AccountSwitcher class="px-3" /> }).await;
    api.push(&app_snapshot([alpha(), broken_bravo.clone()]))
        .await;
    Golden::new(GOLDEN).assert("switcher on one of two", &host);
    drop(host);

    select_account(ALL_ACCOUNTS);
    let host = mount(|| view! { <AccountSwitcher /> }).await;
    api.push(&app_snapshot([
        labelled(alpha(), AccountLabel::Main),
        broken_bravo,
    ]))
    .await;
    click(&find(&host, "button")).await;
    // Where the list goes depends on the layout, which the reference has none of.
    find(&host, "div[tabindex='-1']")
        .set_attribute("style", "left: 0px; width: 272px; top: 6px;")
        .unwrap();
    Golden::new(GOLDEN).assert("switcher open on all", &host);
}

#[wasm_bindgen_test]
async fn gates() {
    let idle_bravo = || with_auth(bravo(), AuthState::Idle);
    let broken_bravo = || with_auth(bravo(), login_failed());
    let broken_alpha = || with_auth(alpha(), login_failed());
    for (name, path, scope, accounts) in [
        (
            "gate asks for one account",
            "/storage",
            ALL_ACCOUNTS,
            vec![alpha(), broken_bravo()],
        ),
        (
            "gate waits for an account",
            "/",
            STEAM_ID_A,
            vec![broken_alpha()],
        ),
        (
            "gate with one broken account",
            "/items",
            ALL_ACCOUNTS,
            vec![alpha(), broken_bravo()],
        ),
        (
            "gate with one idle account",
            "/items",
            ALL_ACCOUNTS,
            vec![alpha(), idle_bravo()],
        ),
        ("gate open", "/items", STEAM_ID_A, vec![alpha()]),
    ] {
        let api = FakeApi::install();
        select_account(scope);
        let host = mount_at("/", move || {
            view! {
                <AccountGate pathname=path>
                    <p>"page"</p>
                </AccountGate>
            }
        })
        .await;
        api.push(&app_snapshot(accounts)).await;
        Golden::new(GOLDEN).assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn the_whole_app() {
    let broken_bravo = || {
        with_auth(
            account(STEAM_ID_B, "Bravo", storage_snapshot()),
            login_failed(),
        )
    };
    for (name, tab, accounts) in [
        ("app signed out", "items", vec![]),
        ("app settings items", "items", vec![alpha()]),
        ("app settings pricing", "pricing", vec![alpha()]),
        (
            "app settings accounts",
            "accounts",
            vec![alpha(), broken_bravo()],
        ),
        ("app settings data", "data", vec![alpha()]),
    ] {
        let api = FakeApi::install();
        select_account(STEAM_ID_A);
        go_to(&format!("/settings?tab={tab}"));
        let host = mount(|| view! { <App /> }).await;
        api.push(&app_snapshot(accounts)).await;
        Golden::new(GOLDEN).assert(name, &host);
    }
}
