use super::Guard;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::convert::FromWasmAbi;
use web_sys::{AddEventListenerOptions, Event, EventTarget};

/// When a listener sees an event: on its way down to the target, or on its way back up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Capture,
    Bubble,
}

/// An event listener that is removed when this is dropped.
#[must_use = "dropping the listener removes it"]
pub struct Listener {
    target: EventTarget,
    event: &'static str,
    phase: Phase,
    handler: Closure<dyn FnMut(Event)>,
}

/// Listens on the window, the document or an element outside the component's own view. Elements
/// in a `view!` take `on:event` instead. Listeners are passive, so they cannot prevent defaults.
pub fn listen<E>(
    target: &EventTarget,
    event: &'static str,
    phase: Phase,
    mut handler: impl FnMut(E) + 'static,
) -> Listener
where
    E: JsCast + FromWasmAbi + 'static,
{
    let handler = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        handler(event.unchecked_into());
    });
    let options = AddEventListenerOptions::new();
    options.set_passive(true);
    options.set_capture(phase == Phase::Capture);
    // Adding a listener only fails for a null callback.
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        handler.as_ref().unchecked_ref(),
        &options,
    );
    Listener {
        target: target.clone(),
        event,
        phase,
        handler,
    }
}

impl Guard for Listener {}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.event,
            self.handler.as_ref().unchecked_ref(),
            self.phase == Phase::Capture,
        );
    }
}
