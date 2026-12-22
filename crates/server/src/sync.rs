use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks `mutex` even after a panic in another holder: the data here is caches and handles that
/// stay valid, and refusing every later request would be worse.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
