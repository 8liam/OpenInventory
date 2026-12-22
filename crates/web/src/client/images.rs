//! Warms the browser's cache with item images.

use crate::dom::{Guard, timeout};
use crate::loaded_images::mark_image_loaded;
use leptos::prelude::window;
use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{HtmlImageElement, IdleRequestOptions};

/// Images requested per idle slice, so preloading never competes with interaction.
const BATCH_SIZE: usize = 10;
/// Longest wait for an idle slice before the batch runs anyway.
const IDLE_TIMEOUT_MS: u32 = 1_000;

thread_local! {
    static REQUESTED: RefCell<HashSet<String>> = RefCell::default();
}

fn load(url: String) {
    let Ok(image) = HtmlImageElement::new() else {
        return;
    };
    image.set_decoding("async");
    let source = url.clone();
    let on_load = Closure::once_into_js(move || mark_image_loaded(url));
    image.set_onload(Some(on_load.unchecked_ref()));
    image.set_src(&source);
}

fn when_idle(run: impl FnOnce() + 'static) {
    let has_idle_callback = js_sys::Reflect::has(&window(), &"requestIdleCallback".into());
    if has_idle_callback.unwrap_or(false) {
        let options = IdleRequestOptions::new();
        options.set_timeout(IDLE_TIMEOUT_MS);
        let run = Closure::once_into_js(run);
        // Fails only for something that is not a function.
        let _ = window().request_idle_callback_with_options(run.unchecked_ref(), &options);
    } else {
        timeout(Duration::ZERO, run).forever();
    }
}

/// Warms the browser cache for `urls` in small idle batches; each URL is requested once.
pub fn preload_images(urls: impl IntoIterator<Item = String>) {
    let mut seen = HashSet::new();
    let pending: VecDeque<String> = REQUESTED.with_borrow(|requested| {
        urls.into_iter()
            .filter(|url| !requested.contains(url) && seen.insert(url.clone()))
            .collect()
    });
    load_next_batch(pending);
}

fn load_next_batch(mut pending: VecDeque<String>) {
    if pending.is_empty() {
        return;
    }
    when_idle(move || {
        for url in pending.drain(..BATCH_SIZE.min(pending.len())) {
            REQUESTED.with_borrow_mut(|requested| requested.insert(url.clone()));
            load(url);
        }
        load_next_batch(pending);
    });
}
