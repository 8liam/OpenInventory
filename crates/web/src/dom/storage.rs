//! `localStorage`, for the few things remembered between visits. It can be unavailable or full
//! (private mode); a choice then lasts for the session, so failures are not reported.

use leptos::prelude::window;
use web_sys::Storage;

fn storage() -> Option<Storage> {
    window().local_storage().ok().flatten()
}

pub fn read_stored(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

pub fn write_stored(key: &str, value: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, value);
    }
}

pub fn remove_stored(key: &str) {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(key);
    }
}
