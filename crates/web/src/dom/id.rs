use std::sync::atomic::{AtomicU32, Ordering};

static NEXT: AtomicU32 = AtomicU32::new(0);

/// An id for wiring labels and descriptions to their control, unique on the page. The Leptos
/// counterpart of `useId`.
pub fn use_id() -> String {
    format!("_r_{}_", NEXT.fetch_add(1, Ordering::Relaxed))
}
