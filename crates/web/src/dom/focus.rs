use leptos::prelude::document;
use wasm_bindgen::JsCast;
use web_sys::{Element, FocusOptions, HtmlElement, Node};

const ROOT_ID: &str = "root";

/// Moves focus to `element`. An element that cannot take focus is left alone, as in the browser.
pub fn focus(element: &HtmlElement) {
    let _ = element.focus();
}

pub fn focus_without_scroll(element: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

/// Moves focus to `target` if the focused element has just been removed, which leaves focus on
/// `<body>` and keyboard users at the top of the page. Focus still inside `closing` (a dialog
/// that has just closed and hidden it) counts as lost too. Focus anywhere else is left alone.
pub fn restore_lost_focus(target: Option<&HtmlElement>, closing: Option<&Element>) {
    let document = document();
    let lost = document.active_element().is_none_or(|active| {
        let on_body = document.body().is_some_and(|body| *body == active);
        let active: &Node = &active;
        on_body || closing.is_some_and(|closing| closing.contains(Some(active)))
    });
    if let (true, Some(target)) = (lost, target) {
        focus_without_scroll(target);
    }
}

/// The element with this id, if it can take focus at all.
pub fn element_by_id(id: &str) -> Option<HtmlElement> {
    document().get_element_by_id(id)?.dyn_into().ok()
}

/// The element the page keeps for the app, `<div id="root">`.
pub fn root_element() -> Option<HtmlElement> {
    element_by_id(ROOT_ID)
}
