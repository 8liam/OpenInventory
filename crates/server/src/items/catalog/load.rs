//! Reads the item data files, from the cache while it is fresh and else from the network.

use std::sync::Arc;

use oi_core::storage::config::item_data;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::Catalog;
use super::build::CatalogFiles;
use super::config::{FIELDS, FIELDS_KEY_PREFIX, REWRITE_DELAY, file};
use super::project::{is_slim, project, signature, to_ascii_json};
use crate::blocking::{self, BlockingError};
use crate::db::{Database, DbError};
use crate::http::{Fetch, FetchError, FetchRequest};

/// The database could not be read at all. A file that is merely missing leaves a gap in the
/// catalog instead.
#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Blocking(#[from] BlockingError),
}

/// Why a file could not be fetched and stored.
#[derive(Debug, thiserror::Error)]
enum FileError {
    #[error(transparent)]
    Fetch(#[from] FetchError),
    #[error("the source returned {0}")]
    Status(u16),
    #[error("not a list of records: {0}")]
    Unreadable(#[from] serde_json::Error),
    #[error("the text is not UTF-8: {0}")]
    Encoding(#[from] std::string::FromUtf8Error),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Blocking(#[from] BlockingError),
}

/// One item data file and where its rows are cached.
#[derive(Clone)]
struct File {
    name: &'static str,
    db: Arc<Database>,
}

/// Rows read from the cache, and whether they still hold fields nobody reads.
struct Cached<T> {
    rows: Vec<T>,
    is_full: bool,
}

/// Reads a list of records. One that lacks what every record needs is left out, so it can't take
/// the rest of its file with it.
fn read_rows<T: DeserializeOwned>(name: &str, json: &str) -> serde_json::Result<Vec<T>> {
    if let Ok(rows) = serde_json::from_str(json) {
        return Ok(rows);
    }
    let records: Vec<Value> = serde_json::from_str(json)?;
    Ok(records
        .into_iter()
        .filter_map(|record| {
            serde_json::from_value(record)
                .inspect_err(|error| tracing::warn!(%name, %error, "item data record left out"))
                .ok()
        })
        .collect())
}

/// Whether the first record of the list has only whitelisted fields; the rest is not looked at.
fn first_is_slim(json: &str) -> bool {
    let records = json.trim_start().strip_prefix('[').unwrap_or_default();
    let first = serde_json::Deserializer::from_str(records)
        .into_iter::<Value>()
        .next();
    match first {
        Some(Ok(record)) => is_slim(&record, FIELDS),
        Some(Err(_)) | None => true,
    }
}

impl File {
    fn rows_key(&self) -> String {
        format!("{}{}", item_data::CACHE_PREFIX, self.name)
    }

    fn fields_key(&self) -> String {
        format!("{FIELDS_KEY_PREFIX}{}", self.name)
    }

    fn mark_current(&self) -> Result<(), DbError> {
        self.db.set_cached(&self.fields_key(), &signature(FIELDS))
    }

    /// A row that can't be read is treated as absent rather than allowed to stop start-up.
    fn parse_cached<T: DeserializeOwned>(&self, json: Option<String>) -> Option<Cached<T>> {
        let json = json.filter(|json| !json.is_empty())?;
        let rows = read_rows(self.name, &json)
            .inspect_err(
                |error| tracing::warn!(file = self.name, %error, "cached item data is corrupt"),
            )
            .ok()?;
        Some(Cached {
            rows,
            is_full: !first_is_slim(&json),
        })
    }

    fn read_fresh<T: DeserializeOwned>(&self) -> Result<Option<Cached<T>>, DbError> {
        let cut_with = self.db.cached_stale(&self.fields_key())?;
        if cut_with.is_some_and(|fields| fields != signature(FIELDS)) {
            return Ok(None);
        }
        let json = self.db.cached(&self.rows_key(), item_data::CACHE_TTL)?;
        drop(json);
        Ok(None)
    }

    fn read_stale<T: DeserializeOwned>(&self) -> Result<Option<Cached<T>>, DbError> {
        Ok(self.parse_cached(self.db.cached_stale(&self.rows_key())?))
    }

    /// Stores what was fetched. The text is checked first, so a 200 with a page of HTML can't
    /// overwrite good stale data.
    fn store<T: DeserializeOwned>(&self, json: &str) -> Result<Vec<T>, FileError> {
        let slim = String::from_utf8(to_ascii_json(&project(json, FIELDS)?)?)?;
        let rows = read_rows(self.name, &slim)?;
        self.db.set_cached(&self.rows_key(), &slim)?;
        self.mark_current()?;
        Ok(rows)
    }

    async fn fetch<T: DeserializeOwned + Send + 'static>(
        &self,
        http: &dyn Fetch,
    ) -> Result<Vec<T>, FileError> {
        let url = format!("{}/{}.json", item_data::BASE_URL, self.name);
        let response = http
            .fetch(FetchRequest::get(url, item_data::FETCH_TIMEOUT))
            .await?;
        if !response.is_ok() {
            return Err(FileError::Status(response.status));
        }
        let file = self.clone();
        blocking::run(move || file.store(&response.text())).await?
    }

    fn rewrite(&self) -> Result<(), FileError> {
        let Some(json) = self.db.cached_stale(&self.rows_key())? else {
            return Ok(());
        };
        let slim = String::from_utf8(to_ascii_json(&project(&json, FIELDS)?)?)?;
        self.db.replace_cached(&self.rows_key(), &slim)?;
        Ok(self.mark_current()?)
    }

    /// Rewrites rows an older version cached with unread fields, once start-up is over. It only
    /// saves space and time, so a locked or full database must not take the server down.
    fn rewrite_later(&self) {
        let file = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(REWRITE_DELAY).await;
            let name = file.name;
            let outcome = blocking::run(move || file.rewrite()).await;
            if let Err(error) = outcome.map_err(FileError::from).flatten() {
                tracing::warn!(file = name, %error, "cached item data could not be rewritten");
            }
        });
    }

    fn accept<T>(&self, cached: Cached<T>) -> Vec<T> {
        if cached.is_full {
            self.rewrite_later();
        }
        cached.rows
    }

    async fn load<T: DeserializeOwned + Send + 'static>(
        self,
        http: &dyn Fetch,
    ) -> Result<Vec<T>, CatalogError> {
        let file = self.clone();
        if let Some(fresh) = blocking::run(move || file.read_fresh()).await?? {
            return Ok(self.accept(fresh));
        }
        match self.fetch(http).await {
            Ok(rows) => return Ok(rows),
            Err(error) => tracing::warn!(file = self.name, %error, "item data unavailable"),
        }
        let file = self.clone();
        let stale = blocking::run(move || file.read_stale()).await??;
        // Stale data beats none.
        Ok(stale.map(|stale| self.accept(stale)).unwrap_or_default())
    }
}

impl Catalog {
    /// Loads every file at once and builds the lookups. A file that is neither cached nor
    /// reachable counts as empty.
    pub async fn load(db: &Arc<Database>, http: &dyn Fetch) -> Result<Self, CatalogError> {
        let file = |name| File {
            name,
            db: Arc::clone(db),
        };
        let (
            skins,
            bases,
            crates,
            keys,
            tools,
            agents,
            collectibles,
            stickers,
            patches,
            graffiti,
            keychains,
            highlights,
            music_kits,
            collections,
        ) = tokio::try_join!(
            file(file::SKINS).load(http),
            file(file::BASES).load(http),
            file(file::CRATES).load(http),
            file(file::KEYS).load(http),
            file(file::TOOLS).load(http),
            file(file::AGENTS).load(http),
            file(file::COLLECTIBLES).load(http),
            file(file::STICKERS).load(http),
            file(file::PATCHES).load(http),
            file(file::GRAFFITI).load(http),
            file(file::KEYCHAINS).load(http),
            file(file::HIGHLIGHTS).load(http),
            file(file::MUSIC_KITS).load(http),
            file(file::COLLECTIONS).load(http),
        )?;
        let files = CatalogFiles {
            skins,
            bases,
            crates,
            keys,
            tools,
            agents,
            collectibles,
            stickers,
            patches,
            graffiti,
            keychains,
            highlights,
            music_kits,
            collections,
        };
        Ok(blocking::run(move || Self::build(files)).await?)
    }
}
