//! `danger-dialog.test.tsx`, ported, and the dialog's DOM against what React rendered.

use crate::support::{
    Golden, all, button, click, exists, find, mount, settle, shows_text, sleep, text_of, until,
};
use leptos::prelude::*;
use oi_web::components::danger_dialog::DangerDialog;
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{Event, EventInit, HtmlElement};

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/primitives.json");

macro_rules! mount_dialog {
    ($open:expr, $confirm:expr, $close:expr) => {
        mount(move || {
            view! {
                <DangerDialog
                    open=$open
                    title="Remove thing?"
                    warning="This cannot be undone."
                    effects=vec!["First effect".to_owned(), "Second effect".to_owned()]
                    acknowledgement="I understand"
                    confirm_label="Remove"
                    working_label="Removing"
                    cancel_label="Back"
                    on_confirm=$confirm
                    on_close=$close
                />
            }
        })
        .await
    };
}

/// Asks the dialog to close as Escape does. Returns whether it may.
fn escape(host: &HtmlElement) -> bool {
    let options = EventInit::new();
    options.set_cancelable(true);
    let cancel = Event::new_with_event_init_dict("cancel", &options).unwrap();
    find(host, "dialog").dispatch_event(&cancel).unwrap()
}

#[wasm_bindgen_test]
async fn it_renders_as_react_does() {
    let golden = Golden::new(GOLDEN);
    let host = mount_dialog!(false, || async { Ok(()) }, |()| ());
    golden.assert("danger dialog closed", &host);
    let host = mount_dialog!(true, || async { Ok(()) }, |()| ());
    golden.assert("danger dialog open", &host);
    click(&find(&host, "input")).await;
    golden.assert("danger dialog acknowledged", &host);
}

#[wasm_bindgen_test]
async fn it_follows_open() {
    let open = RwSignal::new(false);
    let host = mount_dialog!(open, || async { Ok(()) }, |()| ());
    assert!(!exists(&host, "dialog[open]"));
    open.set(true);
    settle().await;
    assert!(exists(&host, "dialog:modal"));
    open.set(false);
    settle().await;
    assert!(!exists(&host, "dialog[open]"));
}

#[wasm_bindgen_test]
async fn confirm_needs_the_tick_and_closes_when_done() {
    let confirmed = RwSignal::new(0);
    let closed = RwSignal::new(0);
    let host = mount_dialog!(
        true,
        move || async move {
            confirmed.update(|count| *count += 1);
            Ok(())
        },
        move |()| closed.update(|count| *count += 1)
    );
    let confirm = button(&host, "Remove");
    click(&confirm).await;
    assert_eq!(confirmed.get_untracked(), 0);
    click(&find(&host, "input")).await;
    click(&confirm).await;
    assert_eq!(confirmed.get_untracked(), 1);
    until(|| closed.get_untracked() == 1).await;
    assert!(!exists(&host, "dialog[open]"));
    // Opened again, it asks again.
    assert!(confirm.has_attribute("disabled"));
}

#[wasm_bindgen_test]
async fn a_failed_confirm_shows_the_error_and_stays_open() {
    let host = mount_dialog!(true, || async { Err("nope".to_owned()) }, |()| ());
    click(&find(&host, "input")).await;
    click(&button(&host, "Remove")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "nope");
    assert!(exists(&host, "dialog[open]"));
}

#[wasm_bindgen_test]
async fn a_second_confirm_is_ignored_while_the_first_runs() {
    let calls = RwSignal::new(0);
    let host = mount_dialog!(
        true,
        move || async move {
            calls.update(|count| *count += 1);
            sleep(Duration::from_millis(100)).await;
            Ok(())
        },
        |()| ()
    );
    click(&find(&host, "input")).await;
    assert!(escape(&host));
    click(&button(&host, "Remove")).await;
    assert!(!escape(&host));
    let busy = button(&host, "Removing");
    assert_eq!(busy.get_attribute("aria-disabled").as_deref(), Some("true"));
    click(&busy).await;
    assert_eq!(calls.get_untracked(), 1);
    assert!(shows_text(&host, "First effect"));
    assert_eq!(all(&host, "li").len(), 2);
    until(|| !exists(&host, "dialog[open]")).await;
}

#[wasm_bindgen_test]
async fn cancel_closes_and_reports_it() {
    let closed = RwSignal::new(0);
    let host = mount_dialog!(true, || async { Ok(()) }, move |()| closed
        .update(|count| *count += 1));
    click(&button(&host, "Back")).await;
    until(|| closed.get_untracked() == 1).await;
}
