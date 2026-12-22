use crate::platform::{EventFeed, StreamEvent};
use futures::channel::mpsc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{EventSource, MessageEvent};

/// An open `EventSource`, closed when dropped.
struct Source {
    source: EventSource,
    _on_message: Closure<dyn Fn(MessageEvent)>,
    _on_error: Closure<dyn Fn()>,
}

impl Drop for Source {
    fn drop(&mut self) {
        self.source.set_onmessage(None);
        self.source.set_onerror(None);
        self.source.close();
    }
}

pub fn open(path: &str) -> EventFeed {
    let (sender, events) = mpsc::unbounded();
    let Ok(source) = EventSource::new(path) else {
        // Refused only for an address that is not a URL.
        let _ = sender.unbounded_send(StreamEvent::Dropped { closed: true });
        return EventFeed::new(events, ());
    };
    // A send fails only once the feed is gone, and the source with it.
    let messages = sender.clone();
    let on_message = Closure::<dyn Fn(MessageEvent)>::new(move |event: MessageEvent| {
        let text = event.data().as_string().unwrap_or_default();
        let _ = messages.unbounded_send(StreamEvent::Message(text));
    });
    let failing = source.clone();
    let on_error = Closure::<dyn Fn()>::new(move || {
        // The browser retries a dropped stream, but gives up for good on a bad response.
        let closed = failing.ready_state() == EventSource::CLOSED;
        let _ = sender.unbounded_send(StreamEvent::Dropped { closed });
    });
    source.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    source.set_onerror(Some(on_error.as_ref().unchecked_ref()));
    let source = Source {
        source,
        _on_message: on_message,
        _on_error: on_error,
    };
    EventFeed::new(events, source)
}
