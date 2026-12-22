use crate::platform::{LocalFuture, Request, RequestError, host};
use gpui::App;
use oi_core::storage::types::AccountScoped;
use serde::Serialize;

/// Asks the server to do something. The result shows up in the live snapshot.
pub fn post_json(
    path: String,
    body: &impl Serialize,
    cx: &App,
) -> LocalFuture<Result<(), RequestError>> {
    let body = serde_json::to_string(body).ok();
    let answer = host(cx).request(Request { path, body });
    Box::pin(async move { answer.await.map(|_| ()) })
}

/// [`post_json`] about one account.
pub fn post(path: String, account_id: &str, cx: &App) -> LocalFuture<Result<(), RequestError>> {
    let account = AccountScoped {
        account_id: account_id.to_owned(),
    };
    post_json(path, &account, cx)
}
