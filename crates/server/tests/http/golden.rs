//! The files `scripts/parity/api.ts` recorded from the TypeScript server.

use std::collections::{BTreeMap, HashMap};
use std::fs;

use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::client::Call;
use crate::test_server::fixtures;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Suite {
    pub name: String,
    pub scenario: String,
    #[serde(default)]
    pub env: HashMap<String, String>,
    #[serde(default)]
    pub sql: String,
    pub serves_static_site: bool,
    pub exchanges: Vec<Exchange>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Exchange {
    pub name: String,
    pub request: Request,
    pub response: Response,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Request {
    method: Option<String>,
    path: String,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    /// `null` is a body too.
    #[serde(default, deserialize_with = "present")]
    body: Option<Box<RawValue>>,
    raw_body: Option<String>,
    #[serde(default)]
    pad_to: usize,
    pub stream: Option<Stream>,
}

fn present<'de, D: Deserializer<'de>>(source: D) -> Result<Option<Box<RawValue>>, D::Error> {
    Box::<RawValue>::deserialize(source).map(Some)
}

/// Holds an event stream open: reads a frame, then one more after each of `then`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Stream {
    pub then: Vec<Request>,
    #[serde(default)]
    pub keep_alive: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Response {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Box<RawValue>,
}

#[derive(Deserialize)]
struct Frame {
    data: Box<RawValue>,
}

/// The JSON as `JSON.stringify` wrote it, before the golden was laid out to diff well.
fn compact(json: &RawValue) -> String {
    let mut compact = String::new();
    let (mut in_string, mut escaped) = (false, false);
    for character in json.get().chars() {
        if in_string || !character.is_whitespace() {
            compact.push(character);
        }
        match character {
            '"' if !escaped => in_string = !in_string,
            '\\' if !escaped => {
                escaped = true;
                continue;
            }
            _ => {}
        }
        escaped = false;
    }
    compact
}

impl Request {
    pub(crate) fn call(&self) -> Call {
        let mut call = Call::get(&self.path);
        if let Some(body) = &self.body {
            call = Call::post(&self.path, &compact(body));
        } else if let Some(raw) = &self.raw_body {
            call.body = raw.clone().into_bytes();
        }
        let padded = call.body.len().max(self.pad_to);
        call.body.resize(padded, b' ');
        call.method.clone_from(&self.method);
        for (name, value) in &self.headers {
            call.headers.retain(|(own, _)| own != name);
            call = call.header(name, value);
        }
        call
    }
}

impl Response {
    /// The recorded body as it was on the wire.
    pub(crate) fn text(&self) -> String {
        let is_json = |kind: &String| kind.starts_with("application/json");
        if self.body.get() == "null" {
            String::new()
        } else if self.headers.get("content-type").is_some_and(is_json) {
            compact(&self.body)
        } else {
            serde_json::from_str(self.body.get()).unwrap()
        }
    }

    /// The recorded frames of an event stream as they were on the wire.
    pub(crate) fn frames(&self) -> Vec<String> {
        let frames: Vec<Box<RawValue>> = serde_json::from_str(self.body.get()).unwrap();
        let text = |frame: &RawValue| match serde_json::from_str::<Frame>(frame.get()) {
            Ok(Frame { data }) => format!("data: {}", compact(&data)),
            Err(_) => serde_json::from_str(frame.get()).unwrap(),
        };
        frames.iter().map(|frame| text(frame)).collect()
    }
}

pub(crate) fn suites() -> Vec<Suite> {
    let files = fs::read_dir(fixtures().join("golden/api")).unwrap();
    let texts = files.map(|file| fs::read_to_string(file.unwrap().path()).unwrap());
    texts
        .map(|text| serde_json::from_str(&text).unwrap())
        .collect()
}
