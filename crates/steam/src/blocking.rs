/// The work panicked, or the runtime is shutting down.
#[derive(Debug, thiserror::Error)]
#[error("background work stopped early: {0}")]
pub struct BlockingError(#[from] tokio::task::JoinError);

/// Runs disk or database work where it may block. Dropping the future does not stop it.
pub(crate) async fn run<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, BlockingError> {
    Ok(tokio::task::spawn_blocking(work).await?)
}
