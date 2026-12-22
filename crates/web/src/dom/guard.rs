use leptos::prelude::on_cleanup;
use send_wrapper::SendWrapper;

/// Something that stops when it is dropped: a listener, a timer or an observer.
pub trait Guard: Sized + 'static {
    /// Keeps the guard until the current owner is cleaned up: when the component unmounts, or,
    /// inside an effect, before its next run.
    fn until_cleanup(self) {
        let held = SendWrapper::new(self);
        on_cleanup(move || drop(held));
    }

    /// Never stops, for the few things that live as long as the page.
    fn forever(self) {
        std::mem::forget(self);
    }
}
