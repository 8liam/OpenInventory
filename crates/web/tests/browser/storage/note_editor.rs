//! `item-note-editor.test.tsx`, ported.

use crate::support::{
    FakeApi, Reply, all, button, click, exists, find, focused, maybe, mount, named, press,
    shows_text, text_of, type_text, until,
};
use leptos::prelude::*;
use oi_core::storage::config::storage_api;
use oi_web::components::item_note_editor::{
    ADD_LABEL, CANCEL_LABEL, EDIT_LABEL, INPUT_LABEL, ItemNoteEditor, SAVE_LABEL,
};
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;

const PATH: &str = storage_api::ITEM_NOTE;
const FIELD: &str = "input, textarea";

macro_rules! editor {
    ($note:expr) => {{
        let note = Signal::stored($note.map(str::to_owned));
        mount(move || {
            view! { <ItemNoteEditor account_id="acc".to_owned() item_id="i1".to_owned() note=note /> }
        })
        .await
    }};
}

#[wasm_bindgen_test]
async fn a_note_is_offered_or_shown() {
    let _api = FakeApi::install();
    let host = editor!(None::<&str>);
    button(&host, ADD_LABEL);
    let host = editor!(Some("keep this"));
    assert!(shows_text(&host, "keep this"));
    button(&host, EDIT_LABEL);
}

#[wasm_bindgen_test]
async fn saving_posts_the_note_and_closes_the_editor() {
    let api = FakeApi::install();
    api.respond(PATH, |_| Reply::json(json!({ "ok": true })));
    let host = editor!(None::<&str>);
    click(&button(&host, ADD_LABEL)).await;
    assert_eq!(focused().unwrap(), named(&host, FIELD, INPUT_LABEL));
    type_text("hello").await;
    click(&button(&host, SAVE_LABEL)).await;
    until(|| !exists(&host, FIELD)).await;
    let calls = api.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        (calls[0].path.as_str(), calls[0].method.as_str()),
        (PATH, "POST")
    );
    let sent = json!({ "accountId": "acc", "id": "i1", "note": "hello" });
    assert_eq!(calls[0].body, Some(sent));
}

#[wasm_bindgen_test]
async fn an_unchanged_note_sends_nothing() {
    let api = FakeApi::install();
    let host = editor!(Some("same"));
    click(&button(&host, EDIT_LABEL)).await;
    click(&button(&host, SAVE_LABEL)).await;
    assert!(api.calls().is_empty());
    assert!(!exists(&host, FIELD));
}

#[wasm_bindgen_test]
async fn escape_and_cancel_close_without_saving() {
    let api = FakeApi::install();
    let host = editor!(None::<&str>);
    click(&button(&host, ADD_LABEL)).await;
    type_text("draft").await;
    press("Escape").await;
    assert!(!exists(&host, FIELD));
    click(&button(&host, ADD_LABEL)).await;
    click(&button(&host, CANCEL_LABEL)).await;
    assert!(!exists(&host, FIELD));
    assert!(api.calls().is_empty());
}

#[wasm_bindgen_test]
async fn a_failed_save_keeps_the_editor_open_with_the_error() {
    let api = FakeApi::install();
    api.respond(PATH, |_| {
        Reply::status(500, json!({ "error": "disk full" }))
    });
    let host = editor!(None::<&str>);
    click(&button(&host, ADD_LABEL)).await;
    type_text("x").await;
    click(&button(&host, SAVE_LABEL)).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "disk full");
    assert!(maybe(&host, FIELD).is_some());
}

#[wasm_bindgen_test]
async fn removing_the_chip_posts_an_empty_note() {
    let api = FakeApi::install();
    api.respond(PATH, |_| Reply::json(json!({ "ok": true })));
    let host = editor!(Some("bye"));
    let buttons = all(&host, "button");
    let remove = buttons.iter().find(|button| {
        let label = button.get_attribute("aria-label").unwrap_or_default();
        label.to_lowercase().contains("remove")
    });
    click(remove.unwrap()).await;
    until(|| api.calls().len() == 1).await;
    let sent = json!({ "accountId": "acc", "id": "i1", "note": "" });
    assert_eq!(api.calls()[0].body, Some(sent));
}
