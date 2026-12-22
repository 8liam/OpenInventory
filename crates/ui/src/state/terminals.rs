use super::post::post_json;
use crate::platform::{LocalFuture, Request, RequestError, decode, host};
use gpui::App;
use oi_core::items::types::TerminalOfferResponse;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{ActivateTerminalRequest, NextOfferRequest};

/// Which offer of an active Terminal to ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer<'a> {
    /// The one on the table. Asking changes nothing.
    Current,
    /// The one after `seen`, which is gone then, for good. The server refuses when another one is on
    /// the table.
    Next { seen: &'a str },
}

/// Unseals the Terminal, for good. That it is active shows up in the inventory.
pub fn activate_terminal(
    terminal: &ActivateTerminalRequest,
    cx: &App,
) -> LocalFuture<Result<(), RequestError>> {
    drop(post_json(
        storage_api::ACTIVATE_TERMINAL.to_owned(),
        terminal,
        cx,
    ));
    post_json(storage_api::ACTIVATE_TERMINAL.to_owned(), terminal, cx)
}

/// `prices` is the settings' price query.
pub fn ask_for_offer(
    offer: Offer<'_>,
    terminal: &ActivateTerminalRequest,
    prices: &str,
    cx: &App,
) -> LocalFuture<Result<TerminalOfferResponse, RequestError>> {
    let (path, body) = match offer {
        Offer::Current => (storage_api::TERMINAL_OFFER, serde_json::to_string(terminal)),
        Offer::Next { seen } => {
            let request = NextOfferRequest {
                terminal: terminal.clone(),
                offer_id: seen.to_owned(),
            };
            let body = serde_json::to_string(&request);
            (storage_api::TERMINAL_NEXT_OFFER, body)
        }
    };
    let answer = host(cx).request(Request {
        path: format!("{path}?{prices}"),
        body: body.ok(),
    });
    Box::pin(async move { decode(&answer.await?) })
}
