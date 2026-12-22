use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use oi_core::storage::types::AuthStatus;
use oi_steam::accounts::{
    AccountManager, AccountManagerOptions, AccountsError, SessionStore, bootstrap_accounts,
};
use oi_steam::gateway::StorageGateway;
use tokio::sync::watch;

use super::config::message;
use super::failure::ApiFailure;
use super::query::{Accounts, PriceScope};
use super::scopes::TrackedScopes;
use crate::blocking::{self, BlockingError};
use crate::cases::{CaseStatsCache, CookieError, CookieSource, HistorySync};
use crate::clock::Clock;
use crate::config::ServerSettings;
use crate::db::{Database, DbError};
use crate::http::Fetch;
use crate::items::catalog::{Catalog, CatalogError};
use crate::items::{CollectCache, CollectRequest, Holdings, UnitContents};
use crate::prices::{PriceBook, PriceBooks};
use crate::upstreams::{GatewayParts, Upstreams};
use crate::watchlist::WatchlistSearch;

/// Why the server could not start.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("the database could not be opened: {0}")]
    Db(#[from] DbError),
    #[error("the item data could not be loaded: {0}")]
    Catalog(#[from] CatalogError),
    #[error("the saved accounts could not be loaded: {0}")]
    Accounts(#[from] AccountsError),
    #[error("the first account could not be connected: {0}")]
    FirstAccount(String),
    #[error(transparent)]
    Blocking(#[from] BlockingError),
}

/// What every request shares.
pub(super) struct App {
    pub settings: ServerSettings,
    pub clock: Arc<dyn Clock>,
    pub http: Arc<dyn Fetch>,
    pub db: Arc<Database>,
    pub catalog: Arc<Catalog>,
    pub accounts: Arc<AccountManager>,
    pub prices: PriceBooks,
    pub history: HistorySync,
    pub case_stats: CaseStatsCache,
    pub search: WatchlistSearch,
    pub collected: CollectCache,
    pub scopes: TrackedScopes,
    /// Held while a value is recorded, so that two requests can't both find one due.
    pub recording: Mutex<()>,
    /// Held from counting the watchlist to adding to it, so it can't grow past its limit.
    pub watchlist: Mutex<()>,
    /// Turns true when the server shuts down.
    pub closing: watch::Sender<bool>,
}

struct GatewayCookies(Arc<AccountManager>);

impl CookieSource for GatewayCookies {
    fn web_cookies<'a>(
        &'a self,
        steam_id: &'a str,
        refresh: bool,
    ) -> BoxFuture<'a, Result<Vec<String>, CookieError>> {
        async move {
            let cookies = async { self.0.get(steam_id)?.web_cookies(refresh).await };
            let cookies = cookies.await.map_err(|error| CookieError(error.message))?;
            Ok(cookies.iter().map(str::to_owned).collect())
        }
        .boxed()
    }
}

impl App {
    pub(super) async fn open(
        settings: ServerSettings,
        upstreams: Upstreams,
    ) -> Result<Self, StartError> {
        let Upstreams {
            clock,
            http,
            zone,
            steam,
        } = upstreams;
        let db = {
            let (data_dir, clock) = (settings.data_dir.clone(), Arc::clone(&clock));
            blocking::run(move || Database::open(&data_dir, clock)).await??
        };
        let db = Arc::new(db);
        let catalog = Arc::new(Catalog::load(&db, &*http).await?);
        let sessions = SessionStore::new(&settings.data_dir);
        let parts = {
            let (catalog, clock) = (Arc::clone(&catalog), Arc::clone(&clock));
            let now = Arc::clone(&clock);
            GatewayParts {
                store: db.clone(),
                sessions: sessions.clone(),
                name_of: Arc::new(move |raw| catalog.describe(raw, clock.now_ms()).view.name),
                now: Arc::new(move || now.now_ms()),
            }
        };
        let store = Arc::clone(&parts.store);
        let accounts = blocking::run(move || {
            let saved = bootstrap_accounts(&*store, &sessions)?;
            AccountManager::new(AccountManagerOptions {
                store,
                sessions,
                create_gateway: steam.create_gateway(parts),
                create_sign_in: steam.create_sign_in(),
                saved,
            })
        });
        let accounts = Arc::new(accounts.await??);
        Ok(Self {
            history: HistorySync::new(
                Arc::clone(&db),
                Arc::clone(&http),
                Arc::new(GatewayCookies(Arc::clone(&accounts))),
                Arc::clone(&clock),
                zone.clone(),
            ),
            case_stats: CaseStatsCache::new(Arc::clone(&db), zone),
            search: WatchlistSearch::new(catalog.market_hash_names()),
            collected: CollectCache::new(Arc::clone(&db), Arc::clone(&clock)),
            prices: PriceBooks::new(Arc::clone(&db), Arc::clone(&http), Arc::clone(&clock)),
            scopes: TrackedScopes::new(Arc::clone(&db)),
            recording: Mutex::default(),
            watchlist: Mutex::default(),
            closing: watch::Sender::new(false),
            settings,
            clock,
            http,
            db,
            catalog,
            accounts,
        })
    }

    /// The account's gateway once it has synced; connects it on first use.
    pub(super) fn ready_gateway(
        &self,
        steam_id: &str,
    ) -> Result<Arc<dyn StorageGateway>, ApiFailure> {
        let gateway = self.accounts.get(steam_id)?;
        if is_ready(&*gateway) {
            Ok(gateway)
        } else {
            Err(ApiFailure::conflict(message::NOT_CONNECTED))
        }
    }

    /// Gateways of every account that is connected right now; the others are skipped, not
    /// waited for.
    pub(super) fn ready_gateways(&self) -> Vec<Arc<dyn StorageGateway>> {
        let mut gateways = self.accounts.all();
        gateways.retain(|gateway| is_ready(&**gateway));
        gateways
    }

    pub(super) fn gateways(
        &self,
        accounts: &Accounts,
    ) -> Result<Vec<Arc<dyn StorageGateway>>, ApiFailure> {
        match accounts {
            Accounts::All => Ok(self.ready_gateways()),
            Accounts::One(steam_id) => Ok(vec![self.ready_gateway(steam_id)?]),
        }
    }

    /// Prices for the scope; `force` asks the source even when the last answer is recent.
    pub(super) async fn load_prices(
        &self,
        scope: &PriceScope,
        force: bool,
    ) -> Result<Arc<PriceBook>, ApiFailure> {
        let book = self.prices.get(&scope.currency, scope.marketplace, force);
        book.await.map_err(|error| {
            ApiFailure::new(
                StatusCode::BAD_GATEWAY,
                format!("Price source unavailable: {error}"),
            )
        })
    }

    pub(super) fn collect_request(
        &self,
        book: &Arc<PriceBook>,
        scope: &PriceScope,
    ) -> CollectRequest {
        CollectRequest {
            catalog: Arc::clone(&self.catalog),
            book: Arc::clone(book),
            scope: scope.to_string(),
        }
    }
}

fn is_ready(gateway: &dyn StorageGateway) -> bool {
    gateway.snapshot().auth.status() == AuthStatus::Ready
}

/// What the account holds now.
pub(super) fn holdings_of(gateway: &dyn StorageGateway) -> Holdings {
    Holdings {
        steam_id: gateway.steam_id().to_owned(),
        // Read before the items: a change in between makes the next request look again.
        revision: gateway.snapshot().revision,
        inventory: gateway.inventory(),
        units: gateway
            .units()
            .into_iter()
            .map(|unit| UnitContents {
                id: unit.id,
                name: unit.name,
                items: unit.items.to_vec(),
            })
            .collect(),
    }
}

pub(super) fn all_holdings(gateways: &[Arc<dyn StorageGateway>]) -> Vec<Holdings> {
    let gateways = gateways.iter();
    gateways.map(|gateway| holdings_of(&**gateway)).collect()
}
