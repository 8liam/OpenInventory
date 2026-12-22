use super::dom::{describe, document, window};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

const CONTEXT_LOST: &str = "webglcontextlost";
const VISIBILITY_CHANGE: &str = "visibilitychange";
/// A page that loses its graphics sooner than this would only lose them again after a reload.
const SHORTEST_RUN_MS: f64 = 10_000.0;

/// Starts the page again when the browser takes the graphics away, which phones do to tabs in the
/// background. GPUI stops drawing then and does not start again by itself.
pub fn reload_when_lost() {
    if let Err(error) = listen() {
        tracing::warn!("lost graphics will not come back: {}", describe(&error));
    }
}

fn listen() -> Result<(), JsValue> {
    let is_lost = Rc::new(Cell::new(false));
    let lost = Rc::clone(&is_lost);
    on(CONTEXT_LOST, move || {
        lost.set(true);
        reload_if_seen();
    })?;
    on(VISIBILITY_CHANGE, move || {
        if is_lost.get() {
            reload_if_seen();
        }
    })
}

/// Listens for as long as the page lives.
fn on(event: &str, handle: impl FnMut() + 'static) -> Result<(), JsValue> {
    let handle = Closure::<dyn FnMut()>::new(handle).into_js_value();
    // The event does not bubble up from the canvas, but it does pass here on its way down.
    document()?.add_event_listener_with_callback_and_bool(event, handle.unchecked_ref(), true)
}

fn reload_if_seen() {
    let Some(window) = window() else {
        return;
    };
    let is_hidden = window.document().is_none_or(|document| document.hidden());
    let uptime = window.performance().map_or(0.0, |clock| clock.now());
    if !is_hidden && uptime > SHORTEST_RUN_MS {
        // Refused only for a page that is not on screen any more.
        let _ = window.location().reload();
    }
}
