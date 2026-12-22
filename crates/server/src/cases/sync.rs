//! Reads an account's inventory history from Steam in the background, page by page.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use futures_util::future::BoxFuture;
use jiff::tz::TimeZone;
use oi_core::cases::types::{HistorySyncState, HistorySyncStatus};
use tokio::sync::oneshot;

use super::client::{HistoryError, PageStart, fetch_history_page};
use super::config::{STALE_AFTER, history_api};
use super::parser::parse_history_page;
use super::types::{HistoryPage, HistoryProgress};
use crate::blocking::{self, BlockingError};
use crate::clock::{Clock, millis};
use crate::db::{Database, DbError};
use crate::http::Fetch;
use crate::sync::lock;

const MS_PER_SECOND: i64 = 1_000;

/// Why no cookies could be had; the message reaches the Cases page.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct CookieError(pub String);

/// Steam Community cookies (`name=value`) for one account's live connection.
pub trait CookieSource: Send + Sync + 'static {
    /// `refresh` asks for a new web session, because Steam turned the last one away.
    fn web_cookies<'a>(
        &'a self,
        steam_id: &'a str,
        refresh: bool,
    ) -> BoxFuture<'a, Result<Vec<String>, CookieError>>;
}

#[derive(Debug, thiserror::Error)]
enum SyncError {
    #[error(transparent)]
    History(#[from] HistoryError),
    #[error(transparent)]
    Cookies(#[from] CookieError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Blocking(#[from] BlockingError),
}

#[derive(Clone, Default)]
struct Run {
    running: bool,
    pages: u32,
    events: u32,
    failure: Option<String>,
}

struct Shared {
    db: Arc<Database>,
    http: Arc<dyn Fetch>,
    cookies: Arc<dyn CookieSource>,
    clock: Arc<dyn Clock>,
    zone: TimeZone,
    /// Per account: one account's failure or progress must never show on another's page.
    runs: Mutex<HashMap<String, Run>>,
}

/// Keeps a sync that was just started from reading. `None` when none was started.
pub type SyncHold = Option<oneshot::Sender<()>>;

#[derive(Clone)]
pub struct HistorySync(Arc<Shared>);

impl HistorySync {
    /// `zone` is the machine's own; Steam is asked to write dates in it.
    pub fn new(
        db: Arc<Database>,
        http: Arc<dyn Fetch>,
        cookies: Arc<dyn CookieSource>,
        clock: Arc<dyn Clock>,
        zone: TimeZone,
    ) -> Self {
        Self(Arc::new(Shared {
            db,
            http,
            cookies,
            clock,
            zone,
            runs: Mutex::default(),
        }))
    }

    /// Blocks; see [`crate::blocking`].
    pub fn status(&self, steam_id: &str) -> Result<HistorySyncStatus, DbError> {
        let progress = self
            .0
            .db
            .load_history_progress(steam_id)?
            .unwrap_or_default();
        let run = lock(&self.0.runs)
            .get(steam_id)
            .cloned()
            .unwrap_or_default();
        let state = match &run.failure {
            _ if run.running => HistorySyncState::Running,
            Some(_) => HistorySyncState::Error,
            None => HistorySyncState::Idle,
        };
        Ok(HistorySyncStatus {
            state,
            pages: run.pages,
            events: run.events,
            complete: progress.complete,
            message: run.failure,
            last_sync_at: Some(progress.updated_at).filter(|at| *at != 0),
        })
    }

    /// Starts a sync unless one is running. `only_if_stale` skips a recently finished history.
    ///
    /// A new sync reads nothing until the returned hold is dropped, so an answer can describe the
    /// account as it was when the sync started.
    ///
    /// Blocks; see [`crate::blocking`]. Call it within a Tokio runtime.
    pub fn start(&self, steam_id: &str, only_if_stale: bool) -> Result<SyncHold, DbError> {
        if only_if_stale && self.is_fresh(steam_id)? {
            return Ok(None);
        }
        {
            let mut runs = lock(&self.0.runs);
            let run = runs.entry(steam_id.to_owned()).or_default();
            if run.running {
                return Ok(None);
            }
            *run = Run {
                running: true,
                ..Run::default()
            };
        }
        let shared = Arc::clone(&self.0);
        let steam_id: Arc<str> = steam_id.into();
        let (hold, released) = oneshot::channel();
        tokio::spawn(async move {
            // Nothing is ever sent: this ends when the hold is dropped.
            let _ = released.await;
            // A task of its own, so that a panic still ends the run.
            let reading = tokio::spawn(read_history(Arc::clone(&shared), Arc::clone(&steam_id)));
            let outcome = match reading.await {
                Ok(outcome) => outcome,
                Err(error) => Err(BlockingError::from(error).into()),
            };
            shared.update(&steam_id, |run| {
                run.running = false;
                run.failure = outcome.err().map(|error| {
                    tracing::warn!(%error, "reading the inventory history failed");
                    error.to_string()
                });
                run.failure = run.failure.take().filter(String::is_empty);
            });
        });
        Ok(Some(hold))
    }

    fn is_fresh(&self, steam_id: &str) -> Result<bool, DbError> {
        let progress = self.0.db.load_history_progress(steam_id)?;
        Ok(progress.is_some_and(|progress| {
            progress.complete && self.0.clock.now_ms() - progress.updated_at < millis(STALE_AFTER)
        }))
    }
}

impl Shared {
    fn update(&self, steam_id: &str, change: impl FnOnce(&mut Run)) {
        change(lock(&self.runs).entry(steam_id.to_owned()).or_default());
    }

    /// One page, riding out rate limits and one stale-session refresh.
    async fn read_page(&self, steam_id: &str, from: &PageStart) -> Result<HistoryPage, SyncError> {
        let mut refreshed = false;
        let mut attempt = 0;
        loop {
            let cookies = self.cookies.web_cookies(steam_id, refreshed).await?;
            let now = self.clock.now_ms();
            let page =
                fetch_history_page(&*self.http, steam_id, &cookies, from, &self.zone, now).await;
            match page {
                Err(HistoryError::Auth(_)) if !refreshed => refreshed = true,
                Err(HistoryError::RateLimited) if attempt < history_api::MAX_RATE_LIMIT_RETRIES => {
                    tokio::time::sleep(history_api::RATE_LIMIT_BACKOFF).await;
                }
                other => return Ok(other?),
            }
            attempt += 1;
        }
    }

    /// Stores what a page holds, and says where the next one starts unless this was the last.
    fn store_page(
        &self,
        steam_id: &str,
        page: HistoryPage,
        already_complete: bool,
    ) -> Result<Option<PageStart>, DbError> {
        let events = parse_history_page(&page, &self.zone);
        let added = self.db.save_history_events(steam_id, &events)?;
        self.update(steam_id, |run| {
            run.pages += 1;
            run.events += u32::try_from(added).unwrap_or(u32::MAX);
        });
        let complete = already_complete || page.cursor.is_none();
        let progress = HistoryProgress {
            complete,
            resume_from: page.cursor.clone().filter(|_| !complete),
            updated_at: self.clock.now_ms(),
        };
        self.db.save_history_progress(steam_id, &progress)?;
        // Once a full pass exists, a page of nothing but known events means we are caught up.
        let caught_up = already_complete && !events.is_empty() && added == 0;
        Ok(page.cursor.filter(|_| !caught_up).map(PageStart::After))
    }
}

async fn read_history(shared: Arc<Shared>, steam_id: Arc<str>) -> Result<(), SyncError> {
    let stored = {
        let (shared, steam_id) = (Arc::clone(&shared), Arc::clone(&steam_id));
        blocking::run(move || shared.db.load_history_progress(&steam_id)).await??
    };
    let already_complete = stored.as_ref().is_some_and(|progress| progress.complete);
    // An unfinished first pass resumes where it stopped; a finished one starts from now.
    let resume = stored
        .filter(|progress| !progress.complete)
        .and_then(|progress| progress.resume_from);
    let mut from = match resume {
        Some(cursor) => PageStart::After(cursor),
        None => PageStart::At(shared.clock.now_ms().div_euclid(MS_PER_SECOND)),
    };
    loop {
        let page = shared.read_page(&steam_id, &from).await?;
        let next = {
            let (shared, steam_id) = (Arc::clone(&shared), Arc::clone(&steam_id));
            blocking::run(move || shared.store_page(&steam_id, page, already_complete)).await??
        };
        let Some(next) = next else {
            return Ok(());
        };
        from = next;
        tokio::time::sleep(history_api::PAGE_GAP).await;
    }
}
