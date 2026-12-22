//! Image URLs decoded earlier this session, so a picture that comes back shows at once instead of
//! fading in again.

use std::cell::RefCell;
use std::collections::HashSet;

thread_local! {
    static LOADED: RefCell<HashSet<String>> = RefCell::default();
}

pub fn is_image_loaded(url: &str) -> bool {
    LOADED.with_borrow(|loaded| loaded.contains(url))
}

pub fn mark_image_loaded(url: String) {
    LOADED.with_borrow_mut(|loaded| loaded.insert(url));
}
