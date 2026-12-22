//! The trade-up endpoints: what can go in, the odds of a pick, and contracts that pay.

use std::sync::Arc;

use oi_core::items::tradeup_types::TradeUpFinderOptions;
use serde::Serialize;
use url::Url;

use super::app::{App, holdings_of};
use super::failure::ApiFailure;
use super::query::{PriceScope, account, parameter, stat_trak_filter};
use crate::blocking;
use crate::items::catalog::Catalog;
use crate::prices::PriceBook;
use crate::tradeup::{
    self, TradeUpCandidate, compute_trade_up, find_trade_ups, list_trade_up_candidates,
};

/// What each calculation works with.
struct Contract<'a> {
    candidates: &'a [TradeUpCandidate<'a>],
    rarity: &'a str,
    catalog: &'a Catalog,
    book: &'a PriceBook,
    currency: &'a str,
}

fn json(value: &impl Serialize) -> Result<Vec<u8>, ApiFailure> {
    Ok(serde_json::to_vec(value)?)
}

/// Prices the account's skins and hands them to `calculate`.
async fn with_candidates(
    app: &Arc<App>,
    url: &Url,
    calculate: impl FnOnce(&Contract<'_>) -> Result<Vec<u8>, ApiFailure> + Send + 'static,
) -> Result<Vec<u8>, ApiFailure> {
    let gateway = app.ready_gateway(&account(url)?)?;
    let scope = PriceScope::read(url)?;
    let rarity = parameter(url, "rarity").unwrap_or_default();
    let book = app.load_prices(&scope, false).await?;
    let app = Arc::clone(app);
    blocking::run(move || {
        let request = app.collect_request(&book, &scope);
        let items = app.collected.collect(holdings_of(&*gateway), &request)?;
        calculate(&Contract {
            candidates: &tradeup::candidates(&[items]),
            rarity: &rarity,
            catalog: &app.catalog,
            book: &book,
            currency: &scope.currency,
        })
    })
    .await?
}

pub(super) async fn candidates(app: &Arc<App>, url: &Url) -> Result<Vec<u8>, ApiFailure> {
    with_candidates(app, url, |contract| {
        json(&list_trade_up_candidates(
            contract.candidates,
            contract.rarity,
            contract.catalog,
            contract.currency,
        ))
    })
    .await
}

pub(super) async fn odds(app: &Arc<App>, url: &Url) -> Result<Vec<u8>, ApiFailure> {
    let ids = parameter(url, "ids").unwrap_or_default();
    with_candidates(app, url, move |contract| {
        let ids: Vec<&str> = ids.split(',').filter(|id| !id.is_empty()).collect();
        json(&compute_trade_up(
            contract.candidates,
            &ids,
            contract.rarity,
            contract.catalog,
            contract.book,
            contract.currency,
        ))
    })
    .await
}

pub(super) async fn find(app: &Arc<App>, url: &Url) -> Result<Vec<u8>, ApiFailure> {
    let stat_trak = stat_trak_filter(url);
    let include_storage = parameter(url, "includeStorage").as_deref() == Some("true");
    with_candidates(app, url, move |contract| {
        let options = TradeUpFinderOptions {
            rarity_id: contract.rarity.to_owned(),
            stat_trak: stat_trak?,
            include_storage,
        };
        json(&find_trade_ups(
            contract.candidates,
            &options,
            contract.catalog,
            contract.book,
            contract.currency,
        ))
    })
    .await
}
