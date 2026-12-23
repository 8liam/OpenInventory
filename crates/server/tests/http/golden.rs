//! What the TypeScript server answered, as recorded in `fixtures/golden/api`.

use std::collections::BTreeMap;
use std::fs;

use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::client::Call;
use crate::test_server::{PASSWORD, fixtures};

/// The suite of a server without the web app's files, which is the only kind there is now.
const WITHOUT_FILES: &str = "no-web-dir";
/// How many recorded answers came out of the web app's files.
const FILE_ANSWERS: usize = 31;
/// A file, no such file, and a folder without an index.
const FILE_STATUSES: [u16; 3] = [200, 404, 500];
const NOT_FILES: [&str; 2] = ["/api/", "/healthz"];

/// The suite of a server that was told more names of its own, which none is any more.
const MORE_HOSTS: &str = "allowed-hosts";
/// The host of [`ANY_HOST`], and the refusal of it from [`HOSTS`].
const HOSTS: &str = "requests";
const FOREIGN_HOST: &str = "Host: evil.example";
/// Any host was fine with the password. Now none is.
const ANY_HOST: (&str, &str) = ("password", "Any host is fine with a password");
/// How many answers refuse a host: six did, and five more do now.
const HOST_REFUSALS: usize = 11;
/// The refusal named two environment variables, which are gone.
const HOST_REFUSED: &str = "Host not allowed";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Suite {
    pub name: String,
    pub scenario: String,
    #[serde(default)]
    env: Environment,
    #[serde(default)]
    pub sql: String,
    pub serves_static_site: bool,
    pub exchanges: Vec<Exchange>,
}

/// The environment the TypeScript server had, which is not where this one gets its settings.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Environment {
    #[serde(rename = "OPENINVENTORY_PASSWORD")]
    password: Option<String>,
    #[serde(rename = "OPENINVENTORY_COMPRESSION")]
    compression: Option<String>,
    #[serde(rename = "OPENINVENTORY_ALLOWED_HOSTS")]
    _allowed_hosts: Option<String>,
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
    /// Leaves the password out: the recorded request is about it.
    #[serde(skip)]
    is_anonymous: bool,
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

#[derive(Clone, Deserialize)]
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

impl Suite {
    /// The recorded server had no password unless the suite is about it. This one always has.
    pub(crate) fn password(&self) -> &str {
        self.env.password.as_deref().unwrap_or(PASSWORD)
    }

    pub(crate) fn compress(&self) -> bool {
        self.env.compression.as_deref() != Some("off")
    }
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
        call.is_anonymous = self.is_anonymous;
        for (name, value) in &self.headers {
            call.headers.retain(|(own, _)| own != name);
            call = call.header(name, value);
        }
        call
    }
}

impl Exchange {
    /// Whether the answer came out of the web app's files, in a suite that had them.
    fn is_file(&self) -> bool {
        let path = &self.request.path;
        !NOT_FILES.iter().any(|start| path.starts_with(start))
            && FILE_STATUSES.contains(&self.response.status)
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

/// Every suite. Where the TypeScript server sent a file of the web app, the answer is the one it gave
/// without them, so those paths are still asked for and have to be refused.
pub(crate) fn suites() -> Vec<Suite> {
    let files = fs::read_dir(fixtures().join("golden/api")).unwrap();
    let texts = files.map(|file| fs::read_to_string(file.unwrap().path()).unwrap());
    let mut suites: Vec<Suite> = texts
        .map(|text| serde_json::from_str(&text).unwrap())
        .collect();
    let without = suites.iter().find(|suite| suite.name == WITHOUT_FILES);
    let refusals: Vec<_> = without
        .unwrap()
        .exchanges
        .iter()
        .map(|exchange| (exchange.request.method.clone(), exchange.response.clone()))
        .collect();
    let with_files = suites.iter_mut().filter(|suite| suite.serves_static_site);
    let mut replaced = 0;
    for exchange in with_files.flat_map(|suite| &mut suite.exchanges) {
        if exchange.is_file() {
            let method = &exchange.request.method;
            let refusal = refusals.iter().find(|(asked, _)| asked == method);
            exchange.response = refusal.unwrap().1.clone();
            replaced += 1;
        }
    }
    assert_eq!(replaced, FILE_ANSWERS);
    refuse_hosts(&mut suites);
    for suite in suites
        .iter_mut()
        .filter(|suite| suite.env.password.is_some())
    {
        for exchange in &mut suite.exchanges {
            exchange.request.is_anonymous = true;
        }
    }
    suites
}

/// Puts today's refusal of a host in place of the recorded one, and of the answers to hosts that were
/// let in for a reason that is gone.
fn refuse_hosts(suites: &mut [Suite]) {
    let hosts = suites.iter().find(|suite| suite.name == HOSTS).unwrap();
    let recorded = hosts.exchanges.iter().find(|one| one.name == FOREIGN_HOST);
    let mut refusal = recorded.unwrap().response.clone();
    let recorded_body = refusal.body.get().to_owned();
    let body = serde_json::json!({ "error": HOST_REFUSED }).to_string();
    let length = body.len().to_string();
    refusal.headers.insert("content-length".to_owned(), length);
    refusal.body = RawValue::from_string(body).unwrap();
    let mut refused = 0;
    for suite in suites {
        for exchange in &mut suite.exchanges {
            if exchange.response.body.get() == recorded_body
                || suite.name == MORE_HOSTS
                || ANY_HOST == (&suite.name, &exchange.name)
            {
                exchange.response = refusal.clone();
                refused += 1;
            }
        }
    }
    assert_eq!(refused, HOST_REFUSALS);
}
