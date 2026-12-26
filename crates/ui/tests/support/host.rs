use super::placeholder::placeholder;
use super::script::{Answer, Script};
use futures::channel::mpsc::{UnboundedSender, unbounded};
use futures::channel::oneshot::{Sender, channel};
use futures::executor::block_on;
use gpui::{App, RenderImage};
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AppSnapshot, AuthStatus};
use oi_server::fixture::CLOCK_MS;
use oi_ui::platform::{
    Download, EventFeed, Host, LocalFuture, PictureError, PictureSource, Request, RequestError,
    StreamEvent,
};
use serde::de::DeserializeOwned;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, LazyLock, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(20);

/// What a request gets instead of the server's answer.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Answers {
    FromServer,
    Never,
    Failure,
    /// Only once [`TestHost::fail_held`] or [`TestHost::pass_held`] is called.
    Held,
}

/// The made-up pictures drawn so far. Every test asks for the same few, and in a debug build drawing them
/// took longer than most of what the tests are about.
static DRAWN: LazyLock<Mutex<HashMap<PictureSource, Arc<RenderImage>>>> =
    LazyLock::new(Mutex::default);

fn drawn(source: PictureSource) -> Arc<RenderImage> {
    if let Some(known) = DRAWN.lock().unwrap().get(&source) {
        return Arc::clone(known);
    }
    // Not under the lock, so that tests draw different pictures at the same time.
    let picture = source.render(&placeholder(&source.url).into());
    let mut all = DRAWN.lock().unwrap();
    Arc::clone(all.entry(source).or_insert(picture))
}

fn failure() -> Answer {
    let body = r#"{"error":"The price list is unreadable"}"#;
    Err(RequestError::refused(500, body))
}

/// The desktop's host with a fixed time in UTC. GPUI's test scheduler accepts work from its own
/// thread only, so answers are waited for on the spot, and the live connection is the test's to
/// drive.
pub struct TestHost {
    server: Rc<dyn Host>,
    stream: RefCell<Option<UnboundedSender<StreamEvent>>>,
    streams_opened: Cell<usize>,
    pub answers: Cell<Answers>,
    /// How long the app waited on the spot for what it gets in the background when people use it.
    waited: Cell<Duration>,
    held: RefCell<Vec<Sender<Answer>>>,
    /// What the server would say in place of its own answer, by the start of the path.
    replaced: RefCell<Vec<(&'static str, String)>>,
    /// The paths of what was only asked for, in order.
    asked: RefCell<Vec<String>>,
    pub posted: RefCell<Vec<Request>>,
    pub saved: RefCell<Vec<Download>>,
    pub opened: RefCell<Vec<String>>,
    pub script: Script,
}

impl TestHost {
    pub(super) fn new(server: Rc<dyn Host>) -> Self {
        Self {
            server,
            stream: RefCell::default(),
            streams_opened: Cell::default(),
            answers: Cell::new(Answers::FromServer),
            waited: Cell::default(),
            held: RefCell::default(),
            replaced: RefCell::default(),
            asked: RefCell::default(),
            posted: RefCell::default(),
            saved: RefCell::default(),
            opened: RefCell::default(),
            script: Script::default(),
        }
    }

    /// Fails what was held. Nobody may be waiting for it any more.
    pub fn fail_held(&self) {
        for held in self.held.take() {
            let _ = held.send(failure());
        }
    }

    /// Answers what was held as the server does when it did what it was asked.
    pub fn pass_held(&self) {
        for held in self.held.take() {
            let _ = held.send(Ok("{}".to_owned()));
        }
    }

    /// Answers `body` to every request for data under `path` from now on.
    pub fn replace(&self, path: &'static str, body: String) {
        let mut replaced = self.replaced.borrow_mut();
        replaced.retain(|(known, _)| *known != path);
        replaced.push((path, body));
    }

    fn replacement(&self, request: &Request) -> Option<String> {
        let replaced = self.replaced.borrow();
        let mut replaced = replaced.iter().filter(|_| request.body.is_none());
        let found = replaced.find(|(path, _)| request.path.starts_with(path));
        found.map(|(_, body)| body.clone())
    }

    /// The paths of the requests for data that started with `path`, in order.
    pub fn asked_for(&self, path: &str) -> Vec<String> {
        let asked = self.asked.borrow();
        let wanted = asked.iter().filter(|asked| asked.starts_with(path));
        wanted.cloned().collect()
    }

    /// The bodies of what was posted to `path`, in order.
    pub fn posted_to(&self, path: &str) -> Vec<String> {
        let posted = self.posted.borrow();
        let to_path = posted.iter().filter(|request| request.path == path);
        to_path.filter_map(|request| request.body.clone()).collect()
    }

    fn send(&self, event: StreamEvent) {
        let stream = self.stream.borrow();
        stream.as_ref().unwrap().unbounded_send(event).unwrap();
    }

    pub fn streams_opened(&self) -> usize {
        self.streams_opened.get()
    }

    pub fn drop_stream(&self) {
        self.send(StreamEvent::Dropped);
    }

    pub fn send_text(&self, text: &str) {
        self.send(StreamEvent::Message(text.to_owned()));
    }

    /// The server's answer, waited for.
    pub fn fetch<T: DeserializeOwned>(&self, path: &str) -> T {
        let request = Request {
            path: path.to_owned(),
            body: None,
        };
        serde_json::from_str(&block_on(self.server.request(request)).unwrap()).unwrap()
    }

    fn wait_for<T>(&self, work: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let outcome = work();
        self.waited.set(self.waited.get() + start.elapsed());
        outcome
    }

    pub fn waited(&self) -> Duration {
        self.waited.get()
    }

    /// Has the server carry out a request the app knows nothing of.
    pub fn carry_out(&self, request: Request) -> Answer {
        block_on(self.server.request(request))
    }

    /// Lets the last post to `path`, which the script holds, through to the server.
    pub fn let_through(&self, path: &str) {
        let request = Request {
            path: path.to_owned(),
            body: self.posted_to(path).pop(),
        };
        self.script.let_go(path, self.carry_out(request));
    }

    /// What was posted to `path` so far, whatever its query: each request's whole path and its body.
    pub fn requests_to(&self, path: &str) -> Vec<(String, String)> {
        let posted = self.posted.borrow();
        let posted = posted.iter().filter(|request| {
            let own = request.path.split('?').next();
            own == Some(path)
        });
        let posted = posted.map(|request| {
            let body = request.body.clone();
            (request.path.clone(), body.unwrap())
        });
        posted.collect()
    }

    pub fn state(&self) -> AppSnapshot {
        self.fetch(storage_api::STATE)
    }

    pub fn send_state(&self, state: &AppSnapshot) {
        self.send_text(&serde_json::to_string(state).unwrap());
    }

    /// The accounts connect in the background once the server runs. Those of some scenarios fail to,
    /// or never get further than the first step.
    pub(super) fn settled_state(&self) -> AppSnapshot {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let state = self.state();
            let mut accounts = state.accounts.iter();
            if accounts.all(|account| account.snapshot.auth.status() != AuthStatus::Idle) {
                return state;
            }
            assert!(Instant::now() < deadline, "an account never connected");
            sleep(Duration::from_millis(20));
        }
    }
}

impl Host for TestHost {
    fn now_ms(&self) -> i64 {
        CLOCK_MS
    }

    fn utc_offset_minutes(&self, _: i64) -> i32 {
        0
    }

    fn year_start(&self, _: i64) -> i64 {
        // 2026-01-01, the year of the fixture's clock.
        1_767_225_600_000
    }

    fn read_stored(&self, key: &str) -> Option<String> {
        self.server.read_stored(key)
    }

    fn write_stored(&self, key: &str, value: &str) {
        self.server.write_stored(key, value);
    }

    fn remove_stored(&self, key: &str) {
        self.server.remove_stored(key);
    }

    fn request(&self, request: Request) -> LocalFuture<Result<String, RequestError>> {
        if request.body.is_some() {
            self.posted.borrow_mut().push(request.clone());
        } else {
            self.asked.borrow_mut().push(request.path.clone());
        }
        let scripted = self
            .script
            .answer(&request, |request| self.carry_out(request));
        if let Some(answer) = scripted {
            return answer;
        }
        match self.answers.get() {
            Answers::Never => Box::pin(std::future::pending()),
            Answers::Failure => Box::pin(std::future::ready(failure())),
            Answers::Held => {
                let (sender, answer) = channel();
                self.held.borrow_mut().push(sender);
                Box::pin(async move { answer.await.unwrap_or_else(|_| failure()) })
            }
            Answers::FromServer => {
                if let Some(body) = self.replacement(&request) {
                    return Box::pin(std::future::ready(Ok(body)));
                }
                let answer = self.wait_for(|| block_on(self.server.request(request)));
                Box::pin(std::future::ready(answer))
            }
        }
    }

    fn events(&self, _: &str) -> EventFeed {
        let (sender, events) = unbounded();
        self.stream.replace(Some(sender));
        self.streams_opened.set(self.streams_opened.get() + 1);
        EventFeed::new(events, ())
    }

    fn picture(
        &self,
        source: PictureSource,
    ) -> LocalFuture<Result<Arc<RenderImage>, PictureError>> {
        let picture = self.wait_for(|| drawn(source));
        Box::pin(std::future::ready(Ok(picture)))
    }

    fn save(&self, download: Download, _: &mut App) {
        self.saved.borrow_mut().push(download);
    }

    fn open_link(&self, link: &str, _: &mut App) {
        self.opened.borrow_mut().push(link.to_owned());
    }
}
