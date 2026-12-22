use leptos::prelude::document;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

pub fn all(root: &Element, selector: &str) -> Vec<HtmlElement> {
    let found = root.query_selector_all(selector).unwrap();
    (0..found.length())
        .filter_map(|index| found.get(index)?.dyn_into().ok())
        .collect()
}

pub fn maybe(root: &Element, selector: &str) -> Option<HtmlElement> {
    all(root, selector).into_iter().next()
}

pub fn exists(root: &Element, selector: &str) -> bool {
    root.query_selector(selector).unwrap().is_some()
}

#[track_caller]
pub fn find(root: &Element, selector: &str) -> HtmlElement {
    maybe(root, selector).unwrap_or_else(|| panic!("no {selector} in {}", root.inner_html()))
}

pub fn text_of(element: &Element) -> String {
    element.text_content().unwrap_or_default()
}

pub fn shows_text(root: &Element, text: &str) -> bool {
    text_of(root).contains(text)
}

/// The first element that matches `selector` and has `text` somewhere in it.
#[track_caller]
pub fn holding(root: &Element, selector: &str, text: &str) -> HtmlElement {
    all(root, selector)
        .into_iter()
        .find(|element| shows_text(element, text))
        .unwrap_or_else(|| panic!("no {selector} with {text:?} in {}", root.inner_html()))
}

/// What assistive tech calls the element: its label, else what labels it, else its text.
fn name_of(element: &Element) -> String {
    if let Some(label) = element.get_attribute("aria-label") {
        return label;
    }
    if let Some(ids) = element.get_attribute("aria-labelledby") {
        let labels = ids
            .split(' ')
            .filter_map(|id| document().get_element_by_id(id));
        return labels
            .map(|label| text_of(&label))
            .collect::<Vec<_>>()
            .join(" ");
    }
    let label = element.closest("label").unwrap();
    text_of(label.as_ref().unwrap_or(element)).trim().to_owned()
}

/// The one element that matches `selector` and is named `name`.
#[track_caller]
pub fn named(root: &Element, selector: &str, name: &str) -> HtmlElement {
    all(root, selector)
        .into_iter()
        .find(|element| name_of(element) == name)
        .unwrap_or_else(|| panic!("no {selector} named {name:?} in {}", root.inner_html()))
}

#[track_caller]
pub fn button(root: &Element, name: &str) -> HtmlElement {
    named(root, "button", name)
}

pub fn focused() -> Option<HtmlElement> {
    document().active_element()?.dyn_into().ok()
}
