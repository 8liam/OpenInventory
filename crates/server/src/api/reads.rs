//! The `GET` endpoints.

use std::sync::Arc;

use axum::response::Response;
use bytes::Bytes;
use oi_core::cases::types::{CaseStats, HistorySyncStatus};
use oi_core::storage::config::storage_api;
use oi_core::watchlist::config::SEARCH_MIN_LENGTH;
use oi_core::watchlist::types::{WatchlistResponse, WatchlistSearchResponse};
use oi_steam::gateway::StorageGateway;
use serde::Serialize;
use url::Url;

use super::app::{App, all_holdings};
use super::failure::ApiFailure;
use super::query::{Accounts, PriceScope, account, opening_kind, parameter};
use super::respond::Encoding;
use super::{events, images, trade_ups};
use crate::blocking;
use crate::clock::millis;
use crate::config::server_limits::SNAPSHOT_INTERVAL;
use crate::dashboard::{DashboardInput, build_dashboard, merge_histories};
use crate::db::SnapshotKey;
use crate::items::views;
use crate::prices::PriceBook;
use crate::watchlist::{
    WatchlistError, build_watchlist_entries, count_owned, js_length, parse_query, to_catalog_item,
};

impl From<WatchlistError> for ApiFailure {
    fn from(error: WatchlistError) -> Self {
        match error {
            WatchlistError::Full => Self::conflict(error.to_string()),
            WatchlistError::InvalidRequest
            | WatchlistError::InvalidName
            | WatchlistError::QueryTooLong
            | WatchlistError::UnknownItem => Self::bad_request(error.to_string()),
        }
    }
}

/// Answers the endpoint `url` names, if there is one.
pub(super) async fn answer(
    app: &Arc<App>,
    url: &Url,
    encoding: &Encoding,
) -> Result<Option<Response>, ApiFailure> {
    let json = match url.path() {
        storage_api::EVENTS => return Ok(Some(events::stream(app))),
        storage_api::IMAGE => return Ok(Some(images::answer(app, url, encoding).await?)),
        storage_api::STATE => serde_json::to_vec(&app.accounts.snapshot())?.into(),
        storage_api::ITEMS => items(app, url).await?,
        storage_api::DASHBOARD => dashboard(app, url).await?.into(),
        storage_api::WATCHLIST => watchlist(app, url).await?.into(),
        storage_api::WATCHLIST_SEARCH => search(app, url).await?.into(),
        storage_api::CASES => cases(app, url).await?.into(),
        storage_api::TRADE_UP => trade_ups::candidates(app, url).await?.into(),
        storage_api::TRADE_UP_ODDS => trade_ups::odds(app, url).await?.into(),
        storage_api::TRADE_UP_FINDER => trade_ups::find(app, url).await?.into(),
        _ => return Ok(None),
    };
    Ok(Some(encoding.json_text(json).await))
}

async fn items(app: &Arc<App>, url: &Url) -> Result<Bytes, ApiFailure> {
    let gateways = app.gateways(&Accounts::read(url)?)?;
    let scope = PriceScope::read(url)?;
    let book = app.load_prices(&scope, false).await?;
    let app = Arc::clone(app);
    let body = blocking::run(move || {
        let request = app.collect_request(&book, &scope);
        app.collected
            .items_body(all_holdings(&gateways), &request, &scope.currency)
    });
    Ok(body.await??)
}

async fn dashboard(app: &Arc<App>, url: &Url) -> Result<Vec<u8>, ApiFailure> {
    let gateways = app.gateways(&Accounts::read(url)?)?;
    let scope = PriceScope::read(url)?;
    {
        let (app, scope) = (Arc::clone(app), scope.clone());
        blocking::run(move || app.scopes.remember(&scope)).await??;
    }
    let book = app.load_prices(&scope, false).await?;
    let app = Arc::clone(app);
    blocking::run(move || {
        let json = dashboard_json(&app, &gateways, &scope, &book)?;
        // After the history is read: the dashboard ends its chart with the present by itself.
        for gateway in &gateways {
            if let Err(error) = app.record_value(&**gateway, &scope, &book) {
                tracing::warn!(%error, "an account's value could not be recorded");
            }
        }
        Ok(json)
    })
    .await?
}

fn dashboard_json(
    app: &App,
    gateways: &[Arc<dyn StorageGateway>],
    scope: &PriceScope,
    book: &Arc<PriceBook>,
) -> Result<Vec<u8>, ApiFailure> {
    let request = app.collect_request(book, scope);
    let parts = app
        .collected
        .collect_all(all_holdings(gateways), &request)?;
    let currency = scope.history_key();
    let series = gateways.iter().map(|gateway| {
        app.db.list_snapshots(SnapshotKey {
            steam_id: gateway.steam_id(),
            currency: &currency,
        })
    });
    let mut series = series.collect::<Result<Vec<_>, _>>()?;
    let history = if series.len() == 1 {
        series.remove(0)
    } else {
        merge_histories(&series, millis(SNAPSHOT_INTERVAL))
    };
    let units: Vec<_> = gateways
        .iter()
        .flat_map(|gateway| gateway.snapshot().units)
        .collect();
    let count = |units: usize| u32::try_from(units).unwrap_or(u32::MAX);
    let dashboard = build_dashboard(&DashboardInput {
        items: &views(&parts).collect::<Vec<_>>(),
        history: &history,
        currency: &scope.currency,
        price_updated_at: Some(book.fetched_at),
        units_loaded: count(units.iter().filter(|unit| unit.loaded).count()),
        units_total: count(units.len()),
        now_ms: app.clock.now_ms(),
    });
    Ok(serde_json::to_vec(&dashboard)?)
}

async fn watchlist(app: &Arc<App>, url: &Url) -> Result<Vec<u8>, ApiFailure> {
    let scope = PriceScope::read(url)?;
    let book = app.load_prices(&scope, false).await?;
    let app = Arc::clone(app);
    blocking::run(move || {
        // Accounts that aren't ready (or none at all) just contribute no owned copies.
        let holdings = all_holdings(&app.ready_gateways());
        let request = app.collect_request(&book, &scope);
        let parts = app.collected.collect_all(holdings, &request)?;
        let owned = count_owned(views(&parts));
        let rows = app.db.list_watchlist()?;
        Ok(serde_json::to_vec(&WatchlistResponse {
            entries: build_watchlist_entries(rows, &app.catalog, &book, &owned),
            currency: scope.currency,
            marketplace: scope.marketplace.as_str().to_owned(),
            price_updated_at: book.fetched_at,
        })?)
    })
    .await?
}

async fn search(app: &Arc<App>, url: &Url) -> Result<Vec<u8>, ApiFailure> {
    let raw = parameter(url, "q");
    let query = parse_query(raw.as_deref())?.to_owned();
    let scope = PriceScope::read(url)?;
    // Too short to search: answer without loading a price book.
    if js_length(&query) < SEARCH_MIN_LENGTH {
        return Ok(serde_json::to_vec(&WatchlistSearchResponse {
            results: Vec::new(),
            currency: scope.currency,
        })?);
    }
    let book = app.load_prices(&scope, false).await?;
    let app = Arc::clone(app);
    blocking::run(move || {
        let names = app.search.find(&query).into_iter();
        Ok(serde_json::to_vec(&WatchlistSearchResponse {
            results: names
                .map(|name| to_catalog_item(name, &app.catalog, &book))
                .collect(),
            currency: scope.currency,
        })?)
    })
    .await?
}

/// `CasesResponse`, written from stats that are shared.
#[derive(Serialize)]
struct CasesWire<'a> {
    stats: &'a CaseStats,
    sync: HistorySyncStatus,
}

async fn cases(app: &Arc<App>, url: &Url) -> Result<Vec<u8>, ApiFailure> {
    let steam_id = account(url)?;
    app.ready_gateway(&steam_id)?;
    let kind = opening_kind(url);
    let app = Arc::clone(app);
    blocking::run(move || {
        // Held until the answer is written, or a quick sync could already show its result in it.
        let _hold = app.history.start(&steam_id, true)?;
        let stats = app.case_stats.get(&steam_id, kind?)?;
        Ok(serde_json::to_vec(&CasesWire {
            stats: &stats,
            sync: app.history.status(&steam_id)?,
        })?)
    })
    .await?
}
