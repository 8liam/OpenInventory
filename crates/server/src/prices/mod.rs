//! Market prices: one book per currency and marketplace, from CSGOTrader's static files.

mod book;
mod feed;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use oi_core::settings::config::Marketplace;
use oi_core::storage::config::price_data;

use crate::blocking::{self, BlockingError};
use crate::clock::{Clock, millis};
use crate::db::{Database, DbError};
use crate::flights::Flights;
use crate::http::{Fetch, FetchError, FetchRequest, FetchResponse};
use crate::sync::lock;

pub use book::{PriceBook, PriceEntry};
use feed::{Rates, UsdPrice};

/// Why there is no price book. The messages reach the user.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PriceError {
    #[error(transparent)]
    Fetch(#[from] FetchError),
    #[error("Price source returned {0}")]
    Status(u16),
    #[error("The price source sent something unreadable: {0}")]
    Unreadable(String),
    #[error("No exchange rate for {0}")]
    NoRate(String),
    #[error("Stored prices are unavailable: {0}")]
    Store(String),
    #[error(transparent)]
    Blocking(#[from] BlockingError),
}

impl From<DbError> for PriceError {
    fn from(error: DbError) -> Self {
        Self::Store(error.to_string())
    }
}

type Feed = Arc<Vec<UsdPrice>>;

struct Shared {
    db: Arc<Database>,
    http: Arc<dyn Fetch>,
    clock: Arc<dyn Clock>,
    memory: Mutex<HashMap<String, Arc<PriceBook>>>,
    loading: Flights<Arc<PriceBook>, PriceError>,
    /// Currencies that refresh together share the download and the reading of it.
    feeds: Flights<Feed, PriceError>,
    rates: Flights<Arc<Rates>, PriceError>,
}

/// Price books: memory, then SQLite, then the network. A failed refresh falls back to the last
/// stored book so a source outage never blanks the dashboard.
#[derive(Clone)]
pub struct PriceBooks(Arc<Shared>);

fn cache_key(id: &str) -> String {
    format!("{}{id}", price_data::CACHE_PREFIX)
}

impl PriceBooks {
    pub fn new(db: Arc<Database>, http: Arc<dyn Fetch>, clock: Arc<dyn Clock>) -> Self {
        Self(Arc::new(Shared {
            db,
            http,
            clock,
            memory: Mutex::default(),
            loading: Flights::default(),
            feeds: Flights::default(),
            rates: Flights::default(),
        }))
    }

    /// The book for a currency and marketplace. `force` skips both caches.
    pub async fn get(
        &self,
        currency: &str,
        marketplace: Marketplace,
        force: bool,
    ) -> Result<Arc<PriceBook>, PriceError> {
        let id = format!("{currency}:{marketplace}");
        if !force && let Some(book) = self.0.cached(&id).await? {
            return Ok(book);
        }
        let loading = self.0.loading.join(&id, || {
            let (shared, id) = (Arc::clone(&self.0), id.clone());
            let currency = currency.to_owned();
            async move { shared.refresh(id, currency, marketplace).await }
        });
        loading.await
    }
}

impl Shared {
    fn is_fresh(&self, book: &PriceBook) -> bool {
        self.clock.now_ms() - book.fetched_at < millis(price_data::CACHE_TTL)
    }

    /// The last book for `id` this process used, however old.
    fn remembered(&self, id: &str) -> Option<Arc<PriceBook>> {
        lock(&self.memory).get(id).cloned()
    }

    fn remember(&self, id: String, book: &Arc<PriceBook>) {
        lock(&self.memory).insert(id, Arc::clone(book));
    }

    async fn cached(self: &Arc<Self>, id: &str) -> Result<Option<Arc<PriceBook>>, PriceError> {
        if let Some(book) = self.remembered(id).filter(|book| self.is_fresh(book)) {
            return Ok(Some(book));
        }
        let (shared, id) = (Arc::clone(self), id.to_owned());
        blocking::run(move || {
            let stored = shared.db.cached(&cache_key(&id), price_data::CACHE_TTL)?;
            let Some(book) = read_stored(stored)? else {
                return Ok(None);
            };
            // Another request may have read the same row meanwhile. What is derived from a book
            // is remembered per book, so both must get the same one: look and store in one go.
            let mut memory = lock(&shared.memory);
            if let Some(book) = memory.get(&id).filter(|book| shared.is_fresh(book)) {
                return Ok(Some(Arc::clone(book)));
            }
            memory.insert(id, Arc::clone(&book));
            Ok(Some(book))
        })
        .await?
    }

    async fn refresh(
        self: Arc<Self>,
        id: String,
        currency: String,
        marketplace: Marketplace,
    ) -> Result<Arc<PriceBook>, PriceError> {
        let failure = match self.fetch_book(&id, currency, marketplace).await {
            Ok(book) => return Ok(book),
            Err(failure) => failure,
        };
        tracing::warn!(%id, error = %failure, "price refresh failed");
        if let Some(book) = self.remembered(&id) {
            return Ok(book);
        }
        let stored = blocking::run(move || {
            let stored = self.db.cached_stale(&cache_key(&id))?;
            read_stored(stored)
        });
        stored.await??.ok_or(failure)
    }

    async fn fetch_book(
        self: &Arc<Self>,
        id: &str,
        currency: String,
        marketplace: Marketplace,
    ) -> Result<Arc<PriceBook>, PriceError> {
        let feed = self.feeds.join(marketplace.as_str(), || {
            let shared = Arc::clone(self);
            async move {
                let response = shared.download(marketplace.as_str()).await?;
                read(move || Ok(Arc::new(feed::read_feed(&response, marketplace)?))).await
            }
        });
        let rates = self.rates.join(price_data::RATES_FILE, || {
            let shared = Arc::clone(self);
            async move {
                let response = shared.download(price_data::RATES_FILE).await?;
                read(move || Ok(Arc::new(response.json()?))).await
            }
        });
        let (feed, rates) = tokio::try_join!(feed, rates)?;
        let rate = feed::rate_of(&rates, &currency).ok_or(PriceError::NoRate(currency))?;
        let (shared, id) = (Arc::clone(self), id.to_owned());
        blocking::run(move || {
            let book = Arc::new(PriceBook::convert(&feed, rate, shared.clock.now_ms()));
            let json = serde_json::to_string(&*book).map_err(DbError::from)?;
            shared.db.set_cached(&cache_key(&id), &json)?;
            shared.remember(id, &book);
            Ok(book)
        })
        .await?
    }

    async fn download(&self, file: &str) -> Result<FetchResponse, PriceError> {
        let url = format!("{}/{file}.json", price_data::BASE_URL);
        let request = FetchRequest::get(url, price_data::FETCH_TIMEOUT);
        let response = self.http.fetch(request).await?;
        if response.is_ok() {
            Ok(response)
        } else {
            Err(PriceError::Status(response.status))
        }
    }
}

/// Reads a download away from the async threads; a feed is several MB.
async fn read<T: Send + 'static>(
    parse: impl FnOnce() -> serde_json::Result<T> + Send + 'static,
) -> Result<T, PriceError> {
    let parsed = blocking::run(parse).await?;
    parsed.map_err(|error| PriceError::Unreadable(error.to_string()))
}

fn read_stored(json: Option<String>) -> Result<Option<Arc<PriceBook>>, PriceError> {
    let Some(json) = json.filter(|json| !json.is_empty()) else {
        return Ok(None);
    };
    let book = serde_json::from_str(&json).map_err(DbError::from)?;
    Ok(Some(Arc::new(book)))
}
