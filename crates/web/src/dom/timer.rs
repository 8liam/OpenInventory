use super::Guard;
use leptos::prelude::window;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// A running timeout or interval, stopped when this is dropped.
#[must_use = "dropping the timer stops it"]
pub struct Timer {
    id: Option<i32>,
    _run: Closure<dyn FnMut()>,
}

fn millis(delay: Duration) -> i32 {
    i32::try_from(delay.as_millis()).unwrap_or(i32::MAX)
}

pub fn timeout(delay: Duration, run: impl FnOnce() + 'static) -> Timer {
    let run = Closure::once(run);
    let id = window()
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            run.as_ref().unchecked_ref(),
            millis(delay),
        )
        .ok();
    Timer { id, _run: run }
}

pub fn interval(period: Duration, run: impl FnMut() + 'static) -> Timer {
    let run = Closure::<dyn FnMut()>::new(run);
    let id = window()
        .set_interval_with_callback_and_timeout_and_arguments_0(
            run.as_ref().unchecked_ref(),
            millis(period),
        )
        .ok();
    Timer { id, _run: run }
}

impl Guard for Timer {}

impl Drop for Timer {
    fn drop(&mut self) {
        // Timeouts and intervals share one id space, so this stops either.
        if let Some(id) = self.id {
            window().clear_timeout_with_handle(id);
        }
    }
}

/// Work waiting for the next frame, cancelled when this is dropped.
#[must_use = "dropping the frame cancels it"]
pub struct Frame {
    id: Option<i32>,
    _run: Closure<dyn FnMut()>,
}

/// Runs `run` just before the browser paints next.
pub fn next_frame(run: impl FnOnce() + 'static) -> Frame {
    let run = Closure::once(run);
    let id = window()
        .request_animation_frame(run.as_ref().unchecked_ref())
        .ok();
    Frame { id, _run: run }
}

impl Guard for Frame {}

impl Drop for Frame {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            // Fails only for an id the browser never gave out.
            let _ = window().cancel_animation_frame(id);
        }
    }
}

/// Runs `run` once the updates caused by the current change are in the DOM, and before the
/// browser paints. Effects and view updates run in no fixed order, so an effect that reads or
/// focuses freshly rendered elements goes through here.
pub fn after_render(run: impl FnOnce() + 'static) {
    leptos::task::spawn_local(async move { run() });
}
