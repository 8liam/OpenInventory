//! Keeps slow work off the threads that serve requests.
//!
//! SQLite calls block, and decoding or searching a large inventory takes milliseconds of CPU, so
//! neither may run on an async worker. There is one rule: everything that touches [`Database`] or
//! a whole inventory is a plain synchronous function, and async code calls it through [`run`],
//! which uses Tokio's blocking pool. A request does all of its work in one `run`, so it pays for
//! one hand-over instead of one per query. Only network calls and timers are async.
//!
//! [`Database`] holds a single connection behind a mutex. SQLite allows one writer anyway, each
//! query takes microseconds, and the lock is never held across an await.
//!
//! [`Database`]: crate::db::Database

use tokio::task::JoinError;

/// The work panicked, or the runtime is shutting down.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("background work stopped early: {0}")]
pub struct BlockingError(String);

impl From<JoinError> for BlockingError {
    fn from(error: JoinError) -> Self {
        Self(error.to_string())
    }
}

/// Runs `work` where it may block. Dropping the future does not stop it.
pub async fn run<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, BlockingError> {
    Ok(tokio::task::spawn_blocking(work).await?)
}
