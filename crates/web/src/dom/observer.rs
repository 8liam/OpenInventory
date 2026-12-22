use super::Guard;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, ResizeObserver, js_sys};

/// Watches elements for size changes until it is dropped.
#[must_use = "dropping the watch stops it"]
pub struct ResizeWatch {
    observer: Option<ResizeObserver>,
    _handler: Closure<dyn FnMut(js_sys::Array)>,
}

impl ResizeWatch {
    /// Calls `on_resize` with every batch of entries; elements are added with `observe`.
    pub fn new(on_resize: impl FnMut(js_sys::Array) + 'static) -> Self {
        let handler = Closure::<dyn FnMut(js_sys::Array)>::new(on_resize);
        let observer = ResizeObserver::new(handler.as_ref().unchecked_ref()).ok();
        Self {
            observer,
            _handler: handler,
        }
    }

    pub fn observe(&self, element: &Element) {
        if let Some(observer) = &self.observer {
            observer.observe(element);
        }
    }

    pub fn unobserve(&self, element: &Element) {
        if let Some(observer) = &self.observer {
            observer.unobserve(element);
        }
    }
}

impl Guard for ResizeWatch {}

impl Drop for ResizeWatch {
    fn drop(&mut self) {
        if let Some(observer) = &self.observer {
            observer.disconnect();
        }
    }
}

/// Calls `on_resize` once the browser has first laid `element` out and whenever its size changes.
pub fn observe_resize(element: &Element, mut on_resize: impl FnMut() + 'static) -> ResizeWatch {
    let watch = ResizeWatch::new(move |_| on_resize());
    watch.observe(element);
    watch
}
