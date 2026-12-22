use std::sync::{Mutex, MutexGuard, PoisonError};

/// Nothing here panics while holding a lock, so a poisoned one still guards sound data.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
