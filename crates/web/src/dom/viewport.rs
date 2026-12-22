use leptos::prelude::window;
use wasm_bindgen::JsValue;

/// The window's inner width and height in px.
pub fn viewport_size() -> (f64, f64) {
    let size = |value: Result<JsValue, JsValue>| {
        value
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or_default()
    };
    (size(window().inner_width()), size(window().inner_height()))
}
