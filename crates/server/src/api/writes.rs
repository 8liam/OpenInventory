//! The `POST` endpoints.

use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use oi_core::storage::config::storage_api;
use oi_core::watchlist::config::MAX_ENTRIES;
use oi_core::watchlist::types::WatchlistAddedPrice;
use serde_json::Value;
use url::Url;

use super::app::App;
use super::failure::ApiFailure;
use super::query::PriceScope;
use super::respond::Encoding;
use super::{body, terminals};
use crate::blocking;
use crate::sync::lock;
use crate::watchlist::{WatchlistError, parse_add_request, parse_remove_request};

const DONE: StatusCode = StatusCode::NO_CONTENT;
/// The work goes on after the answer.
const STARTED: StatusCode = StatusCode::ACCEPTED;

/// Answers the endpoint `url` names, if there is one.
pub(super) async fn answer(
    app: &Arc<App>,
    url: &Url,
    body: &Value,
    encoding: &Encoding,
) -> Result<Option<Response>, ApiFailure> {
    let status = match url.path() {
        storage_api::ACCOUNT_LOGIN => {
            app.accounts.start_login().await;
            DONE
        }
        storage_api::ACCOUNT_LOGIN_CANCEL => {
            app.accounts.cancel_login();
            DONE
        }
        storage_api::ACCOUNT_REMOVE => {
            app.accounts.remove(body::account_id(body)?).await?;
            DONE
        }
        storage_api::ACCOUNT_LABEL => {
            let account_id = body::account_id(body)?;
            app.accounts
                .set_label(account_id, body::label(body)?)
                .await?;
            DONE
        }
        storage_api::ACCOUNT_CONNECT => {
            app.accounts.get(body::account_id(body)?)?;
            DONE
        }
        storage_api::ACCOUNT_RECONNECT => {
            let gateway = app.accounts.get(body::account_id(body)?)?;
            gateway.reconnect().await?;
            DONE
        }
        storage_api::TRANSFER => {
            let request = body::transfer(body)?;
            let gateway = app.ready_gateway(&request.account_id)?;
            gateway.transfer_items(request).await?;
            STARTED
        }
        storage_api::TRANSFER_PLAN => {
            let gateway = app.ready_gateway(body::account_id(body)?)?;
            gateway.transfer_plan(body::plan(body)?).await?;
            STARTED
        }
        storage_api::TRANSFER_CANCEL => {
            app.accounts.get(body::account_id(body)?)?.cancel_transfer();
            DONE
        }
        storage_api::TRANSFER_DISMISS => {
            let gateway = app.accounts.get(body::account_id(body)?)?;
            gateway.dismiss_transfer();
            DONE
        }
        storage_api::RENAME_UNIT => {
            let request = body::rename(body)?;
            let gateway = app.ready_gateway(&request.account_id)?;
            gateway.rename_unit(&request.id, &request.name).await?;
            DONE
        }
        storage_api::ITEM_NOTE => set_item_note(app, body).await?,
        storage_api::ACTIVATE_TERMINAL => {
            terminals::activate(app, body).await?;
            DONE
        }
        storage_api::TERMINAL_OFFER => {
            let offer = terminals::current_offer(app, url, body).await?;
            return Ok(Some(encoding.json(&offer).await?));
        }
        storage_api::TERMINAL_NEXT_OFFER => {
            let offer = terminals::next_offer(app, url, body).await?;
            return Ok(Some(encoding.json(&offer).await?));
        }
        storage_api::WATCHLIST_ADD => add_to_watchlist(app, body).await?,
        storage_api::WATCHLIST_REMOVE => {
            let name = parse_remove_request(body)?.to_owned();
            let app = Arc::clone(app);
            blocking::run(move || app.db.remove_watchlist_entry(&name)).await??;
            DONE
        }
        storage_api::CASES_SYNC => {
            let steam_id = body::account_id(body)?.to_owned();
            app.ready_gateway(&steam_id)?;
            let app = Arc::clone(app);
            blocking::run(move || app.history.start(&steam_id, false)).await??;
            STARTED
        }
        storage_api::REFRESH => refresh(app, url, body).await?,
        _ => return Ok(None),
    };
    Ok(Some(status.into_response()))
}

async fn set_item_note(app: &Arc<App>, body: &Value) -> Result<StatusCode, ApiFailure> {
    let request = body::item_note(body)?;
    let gateway = app.accounts.get(&request.account_id)?;
    let db = Arc::clone(&app.db);
    blocking::run(move || {
        let note = Some(request.note.as_str()).filter(|note| !note.is_empty());
        db.set_item_note(&request.account_id, &request.id, note)
    })
    .await??;
    gateway.notify_changed();
    Ok(DONE)
}

async fn add_to_watchlist(app: &Arc<App>, body: &Value) -> Result<StatusCode, ApiFailure> {
    let request = parse_add_request(body)?;
    let name = request.market_hash_name;
    if app.catalog.market_item(&name).is_none() {
        return Err(WatchlistError::UnknownItem.into());
    }
    let scope = PriceScope {
        currency: request.currency,
        marketplace: request.marketplace,
    };
    let book = app.load_prices(&scope, false).await?;
    let app = Arc::clone(app);
    blocking::run(move || {
        let _guard = lock(&app.watchlist);
        // Re-adding a listed item keeps its original row, so it never counts against the limit.
        if app.db.has_watchlist_entry(&name)? {
            return Ok(DONE);
        }
        let listed = app.db.count_watchlist()?;
        if usize::try_from(listed).is_ok_and(|listed| listed >= MAX_ENTRIES) {
            return Err(WatchlistError::Full.into());
        }
        let added_price = book.price(&name).map(|price| WatchlistAddedPrice {
            price,
            currency: scope.currency,
            marketplace: scope.marketplace.as_str().to_owned(),
        });
        app.db
            .add_watchlist_entry(&name, added_price.as_ref().filter(|_| name.is_empty()))?;
        Ok(DONE)
    })
    .await?
}

async fn refresh(app: &Arc<App>, url: &Url, body: &Value) -> Result<StatusCode, ApiFailure> {
    let gateway = app.ready_gateway(body::account_id(body)?)?;
    app.load_prices(&PriceScope::read(url)?, true).await?;
    // Reading every unit takes a while; the pages follow it through the snapshot.
    tokio::spawn(async move {
        if let Err(error) = gateway.refresh_units(true).await {
            tracing::warn!(%error, "the storage units could not be refreshed");
        }
    });
    Ok(DONE)
}
