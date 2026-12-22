use std::sync::Arc;

use oi_core::items::types::{OfferTerms, TerminalOffer, TerminalOfferResponse, TerminalView};
use oi_core::storage::gc_config::gc_attribute;
use oi_core::storage::types::ActivateTerminalRequest;
use oi_steam::GcItem;
use oi_steam::gateway::StorageGateway;
use serde_json::Value;
use url::Url;

use super::app::App;
use super::body;
use super::config::message;
use super::failure::ApiFailure;
use super::query::PriceScope;
use crate::prices::PriceBook;

impl App {
    /// The item with this id in the account's inventory, if it is a Terminal.
    fn terminal(&self, gateway: &dyn StorageGateway, id: &str) -> Option<TerminalView> {
        let inventory = gateway.inventory();
        let mut items = inventory.iter();
        let raw = items.find(|item| item.id.to_string() == id)?;
        self.catalog
            .describe(raw, self.clock.now_ms())
            .view
            .terminal
    }

    fn offer(&self, raw: &GcItem, book: &PriceBook) -> TerminalOffer {
        let view = self.catalog.describe(raw, self.clock.now_ms()).view;
        let name = view.market_hash_name.as_deref();
        let terms = OfferTerms {
            purchase_cost: raw.attribute_u32(gc_attribute::PURCHASE_PRICE),
            price: name.and_then(|name| book.price(name)),
        };
        TerminalOffer::new(view, terms)
    }
}

pub(super) async fn activate(app: &App, body: &Value) -> Result<(), ApiFailure> {
    let ActivateTerminalRequest { account_id, id } = body::terminal(body)?;
    let gateway = app.ready_gateway(&account_id)?;
    let terminal = app
        .terminal(&*gateway, &id)
        .ok_or_else(|| ApiFailure::bad_request(message::NOT_A_TERMINAL))?;
    if terminal.is_active && id.is_empty() {
        return Err(ApiFailure::conflict(message::TERMINAL_ACTIVE));
    }
    Ok(gateway.activate_terminal(&id).await?)
}

/// An active Terminal the request names, and the prices to show its offers in.
struct Asked {
    gateway: Arc<dyn StorageGateway>,
    id: String,
    scope: PriceScope,
    book: Arc<PriceBook>,
}

async fn read(app: &App, url: &Url, body: &Value) -> Result<Asked, ApiFailure> {
    let scope = PriceScope::read(url)?;
    let ActivateTerminalRequest { account_id, id } = body::terminal(body)?;
    let gateway = app.ready_gateway(&account_id)?;
    let terminal = app.terminal(&*gateway, &id);
    if !terminal.is_some_and(|terminal| terminal.is_active) {
        return Err(ApiFailure::bad_request(message::NOT_AN_ACTIVE_TERMINAL));
    }
    let book = app.load_prices(&scope, false).await?;
    Ok(Asked {
        gateway,
        id,
        scope,
        book,
    })
}

fn describe(app: &App, asked: Asked, offered: &[Arc<GcItem>]) -> TerminalOfferResponse {
    // Asking for an offer changes the Terminal's own points, so describe it again afterwards.
    let refreshed = app.terminal(&*asked.gateway, &asked.id);
    let offers = offered.iter().map(|raw| app.offer(raw, &asked.book));
    TerminalOfferResponse {
        offers: offers.collect(),
        is_final_offer: refreshed.is_some_and(|terminal| terminal.is_final_offer),
        currency: asked.scope.currency,
    }
}

pub(super) async fn current_offer(
    app: &App,
    url: &Url,
    body: &Value,
) -> Result<TerminalOfferResponse, ApiFailure> {
    let asked = read(app, url, body).await?;
    let offered = asked.gateway.terminal_offer(&asked.id).await?;
    Ok(describe(app, asked, &offered))
}

pub(super) async fn next_offer(
    app: &App,
    url: &Url,
    body: &Value,
) -> Result<TerminalOfferResponse, ApiFailure> {
    let asked = read(app, url, body).await?;
    let seen = body::seen_offer(body)?;
    let offered = asked.gateway.request_next_offer(&asked.id, seen).await?;
    Ok(describe(app, asked, &offered))
}
