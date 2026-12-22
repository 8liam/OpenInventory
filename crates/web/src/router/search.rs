//! Search parameters as TanStack Router reads and writes them: values that look like JSON are
//! JSON, so `?q=123` is a number and the text "123" is written `?q=%22123%22`.

use serde_json::{Map, Value};
use std::fmt;
use url::form_urlencoded;

/// The parameters of a URL, in the order they were first written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Search(Map<String, Value>);

impl Search {
    /// Reads a query string, with or without its leading `?`.
    pub fn parse(query: &str) -> Self {
        let query = query.strip_prefix('?').unwrap_or(query);
        let mut params = Map::new();
        for (key, text) in form_urlencoded::parse(query.as_bytes()) {
            match params.get_mut(key.as_ref()) {
                None => {
                    params.insert(key.into_owned(), Value::String(text.into_owned()));
                }
                Some(Value::Array(values)) => values.push(plain_value(&text)),
                Some(first) => {
                    let single = first.as_str().map_or(Value::Null, plain_value);
                    *first = Value::Array(vec![single, plain_value(&text)]);
                }
            }
        }
        for value in params.values_mut() {
            if let Some(json) = value.as_str().and_then(parse_json) {
                *value = json;
            }
        }
        Self(params)
    }

    /// The parameter `key` if it holds text.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(Value::as_str)
    }

    pub fn set(&mut self, key: &str, text: &str) {
        self.0
            .insert(key.to_owned(), Value::String(text.to_owned()));
    }

    /// This search with the text `key` set; for writing a link's search in one expression.
    #[must_use]
    pub fn with(mut self, key: &str, text: &str) -> Self {
        self.set(key, text);
        self
    }

    /// Whether every parameter of `other` is here with the same value.
    pub fn contains(&self, other: &Self) -> bool {
        other
            .0
            .iter()
            .all(|(key, value)| self.0.get(key) == Some(value))
    }
}

/// The query string with its `?`, or nothing when there are no parameters.
impl fmt::Display for Search {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return Ok(());
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        for (key, value) in &self.0 {
            query.append_pair(key, &written(value));
        }
        write!(formatter, "?{}", query.finish())
    }
}

fn written(value: &Value) -> String {
    match value {
        // Text that would be read back as something else goes in quotes.
        Value::String(text) if parse_json(text).is_none() => text.clone(),
        other => other.to_string(),
    }
}

/// A value among several with the same key: these are read as a number, true or false when that
/// is exactly how the value would be printed, and otherwise stay text.
fn plain_value(text: &str) -> Value {
    match parse_json(text) {
        Some(value @ Value::Bool(_)) => value,
        // JavaScript prints 1.0 as 1.
        Some(Value::Number(number)) if number.to_string() == text && !text.ends_with(".0") => {
            Value::Number(number)
        }
        _ => Value::String(text.to_owned()),
    }
}

fn parse_json(text: &str) -> Option<Value> {
    serde_json::from_str(text).ok()
}

#[cfg(test)]
mod tests {
    use super::Search;
    use serde_json::{Map, Value};

    const GOLDEN: &str = include_str!("../../../../fixtures/golden/web/router.json");

    fn cases(name: &str) -> Vec<Value> {
        let golden: Value = serde_json::from_str(GOLDEN).unwrap();
        golden[name].as_array().unwrap().clone()
    }

    /// JavaScript has one number type, so 1 and 1.0 are the same value.
    fn same_numbers(value: &Value) -> Value {
        match value {
            Value::Number(number) => Value::from(number.as_f64().unwrap()),
            Value::Array(values) => values.iter().map(same_numbers).collect(),
            Value::Object(entries) => Value::Object(
                entries
                    .iter()
                    .map(|(key, value)| (key.clone(), same_numbers(value)))
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    #[test]
    fn reads_what_tanstack_router_reads() {
        for case in cases("parse") {
            let text = case["text"].as_str().unwrap();
            let parsed = Value::Object(Search::parse(text).0);
            assert_eq!(
                same_numbers(&parsed),
                same_numbers(&case["search"]),
                "{text}"
            );
        }
    }

    #[test]
    fn writes_what_tanstack_router_writes() {
        for case in cases("stringify") {
            let search: Map<String, Value> = case["search"].as_object().unwrap().clone();
            assert_eq!(Search(search).to_string(), case["text"].as_str().unwrap());
        }
    }

    #[test]
    fn text_survives_the_round_trip() {
        for text in ["AK-47 | Redline", "123", "true", "{", "", "★ 50%"] {
            let query = Search::default().with("q", text).to_string();
            assert_eq!(Search::parse(&query).text("q"), Some(text), "{query}");
        }
    }
}
