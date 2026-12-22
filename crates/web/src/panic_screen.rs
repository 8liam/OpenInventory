//! What a panic leaves on screen. React's error boundary caught what a render threw; a panic in
//! WebAssembly cannot be caught and ends the whole app, wherever it happens.

use crate::components::root_error::RootError;
use crate::dom::{Guard, root_element, timeout};
use leptos::logging::error;
use leptos::mount::mount_to;
use leptos::prelude::*;
use std::panic::{self, PanicHookInfo};
use std::time::Duration;

/// Replaces the page with `RootError` when the app panics. Call once, before the app is mounted.
pub fn install_panic_screen() {
    panic::set_hook(Box::new(|panic| {
        error!("{panic}");
        let detail = message(panic);
        // The panicking code may hold the page's signals, so the screen waits until it is gone.
        timeout(Duration::ZERO, move || show_root_error(detail)).forever();
    }));
}

fn message(panic: &PanicHookInfo<'_>) -> String {
    let payload = panic.payload_as_str();
    payload.unwrap_or_default().to_owned()
}

/// Puts `RootError` where the app was. The app itself is past cleaning up.
pub fn show_root_error(detail: String) {
    if let Some(root) = root_element() {
        root.set_inner_html("");
        mount_to(root, move || view! { <RootError detail=detail /> }).forget();
    }
}
