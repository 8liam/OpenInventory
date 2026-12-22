use crate::support::{FakeApi, Reply};
use oi_core::storage::types::AccountScoped;
use oi_web::client::{RequestError, get_json, post_for_json, post_json};
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;

fn account() -> AccountScoped {
    AccountScoped {
        account_id: "7".to_owned(),
    }
}

#[wasm_bindgen_test]
async fn a_post_sends_json_and_needs_no_answer() {
    let api = FakeApi::install();
    api.respond("/api/", |_| Reply::text(200, ""));
    post_json("/api/refresh?currency=EUR", &account())
        .await
        .unwrap();
    let [call] = api.calls().try_into().unwrap();
    assert_eq!(call.path, "/api/refresh?currency=EUR");
    assert_eq!(call.method, "POST");
    assert_eq!(call.body, Some(json!({ "accountId": "7" })));
}

#[wasm_bindgen_test]
async fn a_post_can_answer_with_data() {
    let api = FakeApi::install();
    api.respond("/api/", |_| Reply::json(json!([1, 2])));
    let numbers: Vec<u32> = post_for_json("/api/numbers", &account()).await.unwrap();
    assert_eq!(numbers, [1, 2]);
}

#[wasm_bindgen_test]
async fn a_refusal_carries_the_servers_reason_or_else_its_status() {
    let api = FakeApi::install();
    api.respond("/api/", |_| {
        Reply::status(409, json!({ "error": "CS2 is running" }))
    });
    let error = post_json("/api/transfer", &account()).await.unwrap_err();
    assert_eq!(error.to_string(), "CS2 is running");
    assert!(!error.is_transient());
    for answer in ["", "{}", "null", "<h1>Bad gateway</h1>"] {
        api.respond("/api/", |_| Reply::text(502, answer));
        let error = post_json("/api/transfer", &account()).await.unwrap_err();
        assert_eq!(error.to_string(), "Request failed (502)", "{answer}");
        assert!(error.is_transient());
    }
}

#[wasm_bindgen_test]
async fn an_unreachable_server_is_worth_a_retry_and_an_unreadable_answer_is_not() {
    let api = FakeApi::install();
    api.respond("/api/", |_| Reply::offline());
    let error = get_json::<String>("/api/text", None).await.unwrap_err();
    assert_eq!(
        error,
        RequestError::Unreachable("Failed to fetch".to_owned())
    );
    assert!(error.is_transient());
    api.respond("/api/", |_| Reply::json(json!(5)));
    let error = get_json::<String>("/api/text", None).await.unwrap_err();
    assert!(matches!(error, RequestError::Unreadable(_)), "{error}");
    assert!(!error.is_transient());
}
