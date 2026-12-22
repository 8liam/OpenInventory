//! Lets callers that want the same thing at the same time share one piece of async work.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use futures_util::FutureExt;
use futures_util::future::{BoxFuture, Shared};

use crate::blocking::BlockingError;
use crate::sync::lock;

type Flight<V, E> = Shared<BoxFuture<'static, Result<V, E>>>;
type Running<V, E> = Arc<Mutex<HashMap<String, Flight<V, E>>>>;

pub(crate) struct Flights<V, E>(Running<V, E>);

impl<V, E> Default for Flights<V, E> {
    fn default() -> Self {
        Self(Running::default())
    }
}

/// Takes the flight off the list when its work ends, however it ends.
struct Landing<V, E> {
    running: Running<V, E>,
    key: String,
}

impl<V, E> Drop for Landing<V, E> {
    fn drop(&mut self) {
        lock(&self.running).remove(&self.key);
    }
}

impl<V, E> Flights<V, E>
where
    V: Clone + Send + Sync + 'static,
    E: Clone + From<BlockingError> + Send + Sync + 'static,
{
    /// Joins the work running for `key`, or starts it. It is spawned, so it finishes (and fills
    /// its cache) even when every caller has gone away.
    pub(crate) fn join<F>(&self, key: &str, start: impl FnOnce() -> F) -> Flight<V, E>
    where
        F: Future<Output = Result<V, E>> + Send + 'static,
    {
        // Held until the flight is listed, so the work cannot land before it is.
        let mut running = lock(&self.0);
        if let Some(flight) = running.get(key) {
            return flight.clone();
        }
        let landing = Landing {
            running: Arc::clone(&self.0),
            key: key.to_owned(),
        };
        let work = start();
        let task = tokio::spawn(async move {
            let _landing = landing;
            work.await
        });
        let flight = async move {
            task.await
                .unwrap_or_else(|error| Err(BlockingError::from(error).into()))
        }
        .boxed()
        .shared();
        running.insert(key.to_owned(), flight.clone());
        flight
    }
}
