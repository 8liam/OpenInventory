use super::find;
use leptos::prelude::document;
use serde_json::Value;
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, Node};

/// Prefix and suffix of generated ids, `_r_1_` and alike.
const ID_START: &str = "_r_";
const ID_END: char = '_';

/// One file of `fixtures/golden/dom`: what the React components rendered, by case name.
pub struct Golden(Value);

impl Golden {
    pub fn new(json: &str) -> Self {
        Self(serde_json::from_str(json).unwrap())
    }

    /// Compares what `host` holds with the case `name`. Everything a user, a stylesheet or a
    /// script can tell apart has to match: elements, namespaces, text, attributes and their
    /// values. The order of attributes is left out, and so are comments, which Leptos uses to
    /// mark places, and the exact numbers in generated ids.
    #[track_caller]
    pub fn assert(&self, name: &str, host: &Element) {
        assert_eq!(outline(host), self.expected(name), "{name}");
    }

    /// Whether `assert` would pass, for waiting until it does.
    pub fn matches(&self, name: &str, host: &Element) -> bool {
        outline(host) == self.expected(name)
    }

    #[track_caller]
    fn expected(&self, name: &str) -> String {
        let html = self.0[name]
            .as_str()
            .unwrap_or_else(|| panic!("no golden {name:?}"));
        let reference: HtmlElement = document().create_element("div").unwrap().unchecked_into();
        reference.set_inner_html(html);
        outline(&reference)
    }
}

/// The children of `root`, one node per line.
fn outline(root: &Element) -> String {
    let mut lines = Vec::new();
    let mut ids = HashMap::new();
    children(root, 0, &mut ids, &mut lines);
    format!("\n{}\n", lines.join("\n"))
}

type Ids = HashMap<String, usize>;

fn children(parent: &Node, depth: usize, ids: &mut Ids, lines: &mut Vec<String>) {
    let nodes = parent.child_nodes();
    let mut text = String::new();
    let indent = "  ".repeat(depth);
    let end_text = |text: &mut String, lines: &mut Vec<String>| {
        if !text.is_empty() {
            lines.push(format!("{indent}{text:?}"));
            text.clear();
        }
    };
    for node in (0..nodes.length()).filter_map(|index| nodes.get(index)) {
        match node.node_type() {
            Node::TEXT_NODE => text.push_str(&node.text_content().unwrap_or_default()),
            Node::ELEMENT_NODE => {
                end_text(&mut text, lines);
                let element: Element = node.unchecked_into();
                lines.push(format!("{indent}{}", tag(&element, ids)));
                children(&element, depth + 1, ids, lines);
            }
            _ => {}
        }
    }
    end_text(&mut text, lines);
}

fn tag(element: &Element, ids: &mut Ids) -> String {
    let mut attributes: Vec<String> = Vec::new();
    // Sorted before the ids are numbered, so the numbering doesn't depend on attribute order.
    let mut names: Vec<String> = element
        .get_attribute_names()
        .iter()
        .filter_map(|name| name.as_string())
        .collect();
    names.sort();
    for name in names {
        let value = if name == "style" {
            style(element)
        } else {
            element.get_attribute(&name).unwrap_or_default()
        };
        attributes.push(format!(" {name}={:?}", number_ids(&value, ids)));
    }
    let namespace = match element.namespace_uri() {
        Some(uri) if uri.ends_with("svg") => "svg:",
        _ => "",
    };
    format!(
        "<{namespace}{}{}>",
        element.tag_name().to_lowercase(),
        attributes.concat()
    )
}

/// The inline style as the browser understood it, in alphabetical order.
fn style(element: &Element) -> String {
    let declaration = web_sys::js_sys::Reflect::get(element, &"style".into()).unwrap();
    let declaration: web_sys::CssStyleDeclaration = declaration.unchecked_into();
    let mut parts: Vec<String> = (0..declaration.length())
        .map(|index| {
            let property = declaration.item(index);
            let value = declaration.get_property_value(&property).unwrap();
            format!("{property}: {value};")
        })
        .collect();
    parts.sort();
    parts.join(" ")
}

/// Renumbers generated ids by first appearance.
fn number_ids(value: &str, ids: &mut Ids) -> String {
    let mut result = String::new();
    let mut rest = value;
    while let Some((before, after)) = rest.split_once(ID_START) {
        let Some((id, tail)) = after.split_once(ID_END) else {
            break;
        };
        let next = ids.len();
        let number = *ids.entry(id.to_owned()).or_insert(next);
        result.push_str(&format!("{before}{ID_START}{number}{ID_END}"));
        rest = tail;
    }
    result + rest
}

/// Gives an open select's list the place it has in the golden. That depends on the page it is laid
/// out in, so it is checked natively.
pub fn same_place(golden: &str, host: &HtmlElement, name: &str) {
    let golden: Value = serde_json::from_str(golden).unwrap();
    let reference: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    reference.set_inner_html(golden[name].as_str().unwrap());
    for selector in ["[tabindex='-1'][style]", "[role=listbox]"] {
        let style = find(&reference, selector).get_attribute("style").unwrap();
        let ours = find(host, selector);
        assert!(!ours.get_attribute("style").unwrap().is_empty());
        ours.set_attribute("style", &style).unwrap();
    }
}
