//! HTTP by hand, so a test controls every byte of the request, `..` in a path included.

use std::io::Read;
use std::net::SocketAddr;
use std::time::Duration;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use flate2::read::GzDecoder;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::test_server::PASSWORD;

const HEAD_END: &[u8] = b"\r\n\r\n";
const FRAME_END: &[u8] = b"\n\n";
const LINE_END: &[u8] = b"\r\n";
/// Longer than the 15 s between keep-alives.
const PATIENCE: Duration = Duration::from_secs(20);

/// The header that signs in with `pair`, a name and a password.
pub(crate) fn basic(pair: &str) -> String {
    format!("Basic {}", BASE64_STANDARD.encode(pair))
}

#[derive(Clone, Default)]
pub(crate) struct Call {
    /// `GET` unless there is a body.
    pub method: Option<String>,
    pub path: String,
    /// Replaces a default header of the same name. `{host}` becomes the server's address.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// Sends no password by itself.
    pub is_anonymous: bool,
}

impl Call {
    pub(crate) fn get(path: &str) -> Self {
        Self {
            path: path.to_owned(),
            ..Self::default()
        }
    }

    pub(crate) fn post(path: &str, json: &str) -> Self {
        Self {
            body: json.as_bytes().to_vec(),
            ..Self::get(path)
        }
        .header("content-type", "application/json")
    }

    pub(crate) fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    pub(crate) fn anonymous(mut self) -> Self {
        self.is_anonymous = true;
        self
    }

    fn bytes(&self, host: &str) -> Vec<u8> {
        let implied = if self.body.is_empty() { "GET" } else { "POST" };
        let method = self.method.as_deref().unwrap_or(implied);
        let mut head = format!("{method} {} HTTP/1.1\r\n", self.path);
        let length = self.body.len().to_string();
        let credentials = basic(&format!("anyone:{PASSWORD}"));
        let mut defaults = vec![("host", host), ("connection", "close")];
        let given = |name: &str| self.headers.iter().any(|(own, _)| own == name);
        if !self.is_anonymous {
            defaults.push(("authorization", &credentials));
        }
        if !self.body.is_empty() && !given("transfer-encoding") {
            defaults.push(("content-length", &length));
        }
        for (name, value) in defaults.into_iter().filter(|(name, _)| !given(name)) {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {}\r\n", value.replace("{host}", host)));
        }
        head.push_str("\r\n");
        [head.as_bytes(), &self.body].concat()
    }
}

#[derive(Debug)]
pub(crate) struct Answer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    /// As sent, but no longer chunked or gzipped.
    pub body: Vec<u8>,
}

impl Answer {
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        let mut headers = self.headers.iter();
        let (_, value) = headers.find(|(own, _)| own == name)?;
        Some(value)
    }

    pub(crate) fn text(&self) -> &str {
        std::str::from_utf8(&self.body).unwrap()
    }
}

/// An answer that is still arriving.
pub(crate) struct Incoming {
    stream: TcpStream,
    pub status: u16,
    pub headers: Vec<(String, String)>,
    raw: Vec<u8>,
    /// Of an event stream: what has not been handed out as a frame yet.
    text: Vec<u8>,
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Moves the chunks that have arrived whole from `raw` to `body`. True at the last one.
fn dechunk(raw: &mut Vec<u8>, body: &mut Vec<u8>) -> bool {
    let mut taken = 0;
    let mut is_whole = false;
    while let Some(line) = find(&raw[taken..], LINE_END) {
        let size = std::str::from_utf8(&raw[taken..taken + line]).unwrap();
        let size = usize::from_str_radix(size, 16).unwrap();
        let start = taken + line + LINE_END.len();
        let end = start + size + LINE_END.len();
        if raw.len() < end {
            break;
        }
        body.extend_from_slice(&raw[start..start + size]);
        taken = end;
        if size == 0 {
            is_whole = true;
            break;
        }
    }
    raw.drain(..taken);
    is_whole
}

/// Sends a request and reads the head of its answer.
pub(crate) async fn open(address: SocketAddr, call: &Call) -> Incoming {
    let mut stream = TcpStream::connect(address).await.unwrap();
    // A refused body is answered before it is read, so a failed write is not a failed request.
    let _ = stream.write_all(&call.bytes(&address.to_string())).await;
    let mut incoming = Incoming {
        stream,
        status: 0,
        headers: Vec::new(),
        raw: Vec::new(),
        text: Vec::new(),
    };
    let end = loop {
        if let Some(end) = find(&incoming.raw, HEAD_END) {
            break end;
        }
        assert!(incoming.read_more().await, "no answer to {}", call.path);
    };
    let head = String::from_utf8(incoming.raw[..end].to_vec()).unwrap();
    let mut lines = head.split("\r\n");
    let status = lines.next().unwrap().split(' ').nth(1).unwrap();
    incoming.status = status.parse().unwrap();
    incoming.headers = lines
        .map(|line| line.split_once(": ").unwrap())
        .map(|(name, value)| (name.to_lowercase(), value.to_owned()))
        .collect();
    incoming.raw.drain(..end + HEAD_END.len());
    incoming
}

/// Sends a request and reads the whole answer.
pub(crate) async fn send(address: SocketAddr, call: &Call) -> Answer {
    let mut incoming = open(address, call).await;
    while incoming.read_more().await {}
    let mut answer = Answer {
        status: incoming.status,
        headers: incoming.headers,
        body: incoming.raw,
    };
    if answer.header("transfer-encoding") == Some("chunked") && !answer.body.is_empty() {
        let mut body = Vec::new();
        assert!(
            dechunk(&mut answer.body, &mut body),
            "the answer to {} was cut short",
            call.path
        );
        answer.body = body;
    }
    if answer.header("content-encoding") == Some("gzip") && !answer.body.is_empty() {
        let mut plain = Vec::new();
        let mut decoder = GzDecoder::new(&answer.body[..]);
        decoder.read_to_end(&mut plain).unwrap();
        answer.body = plain;
    }
    answer
}

impl Incoming {
    /// False once the server has closed the connection.
    async fn read_more(&mut self) -> bool {
        let read = timeout(PATIENCE, self.stream.read_buf(&mut self.raw));
        read.await.expect("the server went quiet").unwrap() > 0
    }

    /// The next event of a stream, without the blank line that ends it. `None` at its end.
    pub(crate) async fn next_frame(&mut self) -> Option<String> {
        loop {
            if let Some(end) = find(&self.text, FRAME_END) {
                let frame = String::from_utf8(self.text[..end].to_vec()).unwrap();
                self.text.drain(..end + FRAME_END.len());
                return Some(frame);
            }
            let is_whole = dechunk(&mut self.raw, &mut self.text);
            let has_frame = find(&self.text, FRAME_END).is_some();
            if !has_frame && (is_whole || !self.read_more().await) {
                return None;
            }
        }
    }
}
