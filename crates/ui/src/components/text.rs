use gpui::{Div, Pixels, SharedString, div, prelude::*, px};
use std::cell::RefCell;

thread_local! {
    /// The texts named since a test last asked. GPUI names nothing outside of tests, so it stays
    /// empty there.
    static NAMED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Every text built since the last call, so a test that misses one can say what was there.
pub fn take_named() -> Vec<String> {
    NAMED.with(RefCell::take)
}

/// A piece of text in the surrounding style. Everything the user reads goes through here, so a
/// test can ask for the text and where it is drawn: `debug_bounds("text:Refresh")`.
pub fn text(content: impl Into<SharedString>) -> Div {
    let content = content.into();
    named(&content).child(content.clone())
}

/// A box a test finds by the text it stands for.
pub fn named(content: &SharedString) -> Div {
    div().debug_selector(|| {
        NAMED.with(|named| named.borrow_mut().push(content.to_string()));
        format!("text:{content}")
    })
}

/// Text on one line that ends in an ellipsis when it does not fit.
pub fn truncated(content: impl Into<SharedString>) -> Div {
    text(content).min_w(px(0.0)).truncate()
}

/// Text that breaks between words and is no wider than `width`.
pub fn paragraph(content: impl Into<SharedString>, width: Option<Pixels>) -> Div {
    text(content)
        .whitespace_normal()
        .when_some(width, |text, width| text.max_w(width))
}
