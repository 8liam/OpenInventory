use crate::platform::{LocalFuture, Request, RequestError, decode, host};
use gpui::App;
use oi_core::items::types::TerminalOfferResponse;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::ActivateTerminalRequest;

/// Which offer of an active Terminal to ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The one on the table. Asking changes nothing.
    Current,
    /// The one after it. The one on the table is gone then, for good.
    Next,
}

fn ask(
    path: String,
    terminal: &ActivateTerminalRequest,
    cx: &App,
) -> LocalFuture<Result<String, RequestError>> {
    let body = serde_json::to_string(terminal).ok();
    host(cx).request(Request { path, body })
}

/// Unseals the Terminal, for good. That it is active shows up in the inventory.
pub fn activate_terminal(
    terminal: &ActivateTerminalRequest,
    cx: &App,
) -> LocalFuture<Result<(), RequestError>> {
    let answer = ask(storage_api::ACTIVATE_TERMINAL.to_owned(), terminal, cx);
    Box::pin(async move { answer.await.map(|_| ()) })
}

/// `prices` is the settings' price query.
pub fn ask_for_offer(
    offer: Offer,
    terminal: &ActivateTerminalRequest,
    prices: &str,
    cx: &App,
) -> LocalFuture<Result<TerminalOfferResponse, RequestError>> {
    let path = match offer {
        Offer::Current => storage_api::TERMINAL_OFFER,
        Offer::Next => storage_api::TERMINAL_NEXT_OFFER,
    };
    let answer = ask(format!("{path}?{prices}"), terminal, cx);
    Box::pin(async move { decode(&answer.await?) })
}
