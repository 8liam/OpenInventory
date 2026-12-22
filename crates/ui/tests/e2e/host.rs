//! The desktop's own host with the test's hands on it. Requests and the live connection go to the
//! server over its real socket; the test decides when their answers reach the interface, because
//! GPUI's test scheduler takes work from its own thread only.

use super::world::PATIENCE;
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use futures::channel::oneshot::{Sender, channel};
use gpui::{App, RenderImage};
use oi_core::storage::config::storage_api;
use oi_core::storage::types::AppSnapshot;
use oi_server::fixture::CLOCK_MS;
use oi_ui::platform::{
    Download, EventFeed, Host, LocalFuture, PictureError, PictureSource, Request, RequestError,
    StreamEvent,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::{Builder, Runtime};
use tokio::time::{sleep, timeout};

type Answer = Result<String, RequestError>;

/// What the interface hears when an answer does not arrive.
pub const LOST_ANSWER: &str = "The connection was lost";

/// A request the server is working on, whose answer the interface has not been given.
struct Parked {
    path: String,
    answer: LocalFuture<Answer>,
    reply: Sender<Answer>,
}

pub struct LiveHost {
    native: Rc<dyn Host>,
    /// Only for waiting with a limit; the server has its own threads.
    waiter: Runtime,
    /// The real connection, and where its messages go once the test passes them on.
    stream: RefCell<Option<EventFeed>>,
    interface: RefCell<Option<UnboundedSender<StreamEvent>>>,
    /// The newest state the interface has been given.
    shown: RefCell<Option<AppSnapshot>>,
    /// Every request the interface made, in order.
    pub requests: RefCell<Vec<Request>>,
    deferred: RefCell<Vec<&'static str>>,
    parked: RefCell<Vec<Parked>>,
    /// Paths whose next answer gets lost on the way back.
    lost: RefCell<Vec<&'static str>>,
    /// How often the interface opened the live connection.
    opened: Cell<usize>,
    pub saved: RefCell<Vec<Download>>,
    /// The addresses the interface handed to the system's browser.
    pub links: RefCell<Vec<String>>,
    witness: RefCell<Option<Witness>>,
}

type Witness = Box<dyn Fn() -> Vec<String>>;

fn own_path(path: &str) -> &str {
    path.split('?').next().unwrap_or(path)
}

impl LiveHost {
    pub fn new(native: Rc<dyn Host>) -> Self {
        Self {
            native,
            waiter: Builder::new_current_thread().enable_time().build().unwrap(),
            stream: RefCell::default(),
            interface: RefCell::default(),
            shown: RefCell::default(),
            requests: RefCell::default(),
            deferred: RefCell::default(),
            parked: RefCell::default(),
            lost: RefCell::default(),
            opened: Cell::default(),
            saved: RefCell::default(),
            links: RefCell::default(),
            witness: RefCell::default(),
        }
    }

    #[track_caller]
    fn wait<T>(&self, what: &str, work: impl Future<Output = T>) -> T {
        let waited = self
            .waiter
            .block_on(async { timeout(PATIENCE, work).await });
        waited.unwrap_or_else(|_| panic!("{what} never came\n{}", self.report()))
    }

    /// What a wait that gave up knew last: the state on screen and what Steam was asked.
    fn report(&self) -> String {
        let shown = self.shown.borrow();
        let accounts = shown.as_ref().map(|state| &state.accounts);
        let state = serde_json::to_string(&accounts).unwrap_or_default();
        let witness = self.witness.borrow();
        let asked = witness.as_ref().map(|witness| witness());
        format!("last state: {state}\nSteam was asked: {asked:?}")
    }

    /// Whoever can say what Steam was asked, for the report of a wait that gives up.
    pub fn set_witness(&self, witness: impl Fn() -> Vec<String> + 'static) {
        self.witness.replace(Some(Box::new(witness)));
    }

    /// The state the server has now, asked for beside the interface.
    pub fn state(&self) -> AppSnapshot {
        let request = Request {
            path: storage_api::STATE.to_owned(),
            body: None,
        };
        let answer = self.wait("the server's state", self.native.request(request));
        serde_json::from_str(&answer.unwrap()).unwrap()
    }

    /// Waits until there is a server again.
    pub fn until_answered(&self) {
        let answered = async {
            let state = || Request {
                path: storage_api::STATE.to_owned(),
                body: None,
            };
            while self.native.request(state()).await.is_err() {
                sleep(Duration::from_millis(50)).await;
            }
        };
        self.wait("another server", answered);
    }

    /// What the server answers to `path` now, asked for beside the interface.
    pub fn fetch(&self, path: &str) -> serde_json::Value {
        let request = Request {
            path: path.to_owned(),
            body: None,
        };
        let answer = self.wait(path, self.native.request(request));
        serde_json::from_str(&answer.unwrap()).unwrap()
    }

    pub fn shown(&self) -> Option<AppSnapshot> {
        self.shown.borrow().clone()
    }

    /// Hands the next message of the live connection to the interface. `None` once it has ended.
    #[track_caller]
    pub fn pass_on(&self) -> Option<AppSnapshot> {
        let event = {
            let mut stream = self.stream.borrow_mut();
            let stream = stream.as_mut().unwrap();
            self.wait("a message of the live connection", stream.next())
        };
        let event = event.unwrap_or(StreamEvent::Dropped);
        let state = match &event {
            StreamEvent::Message(text) => serde_json::from_str::<AppSnapshot>(text).ok(),
            StreamEvent::Dropped => None,
        };
        if let Some(interface) = self.interface.borrow().as_ref() {
            // The interface may have closed its end.
            let _ = interface.unbounded_send(event);
        }
        if state.is_some() {
            self.shown.replace(state.clone());
        }
        state
    }

    /// Passes messages on until the interface has a state that is `wanted`.
    #[track_caller]
    pub fn until(&self, wanted: impl Fn(&AppSnapshot) -> bool) -> AppSnapshot {
        loop {
            if let Some(state) = self.shown().filter(&wanted) {
                return state;
            }
            let next = self.pass_on();
            assert!(next.is_some(), "the live connection ended");
        }
    }

    /// Passes on everything up to the state the server has now.
    #[track_caller]
    pub fn catch_up(&self) -> AppSnapshot {
        let revision = self.state().revision;
        self.until(|state| state.revision >= revision)
    }

    /// Answers to `path` wait for [`finish`](Self::finish), while the server works on them.
    pub fn defer(&self, path: &'static str) {
        self.deferred.borrow_mut().push(path);
    }

    pub fn parked(&self, path: &str) -> usize {
        let parked = self.parked.borrow();
        parked.iter().filter(|parked| parked.path == path).count()
    }

    /// Waits for the server's answer to the oldest deferred request to `path` and hands it over.
    #[track_caller]
    pub fn finish(&self, path: &str) -> Answer {
        let parked = {
            let mut parked = self.parked.borrow_mut();
            let oldest = parked.iter().position(|parked| parked.path == path);
            parked.remove(oldest.unwrap_or_else(|| panic!("nothing waits for {path}")))
        };
        self.deferred
            .borrow_mut()
            .retain(|deferred| *deferred != path);
        let answer = self.wait(path, parked.answer);
        // Whoever asked may be gone.
        let _ = parked.reply.send(answer.clone());
        answer
    }

    /// What was posted to `path`, whatever its query: the bodies, in order.
    pub fn posted_to(&self, path: &str) -> Vec<String> {
        let requests = self.requests.borrow();
        let to_path = requests
            .iter()
            .filter(|request| own_path(&request.path) == path);
        to_path.filter_map(|request| request.body.clone()).collect()
    }

    /// The server does what the next request to `path` asks, and the answer never arrives.
    pub fn lose_answer(&self, path: &'static str) {
        self.lost.borrow_mut().push(path);
    }

    /// The live connection breaks. The interface is told, and opens another when it wants to.
    pub fn drop_stream(&self) {
        self.stream.take();
        if let Some(interface) = self.interface.take() {
            let _ = interface.unbounded_send(StreamEvent::Dropped);
        }
    }

    pub fn streams_opened(&self) -> usize {
        self.opened.get()
    }

    /// Closes the live connection from this side, as quitting does.
    pub fn hang_up(&self) {
        self.stream.take();
        self.interface.take();
    }
}

impl Host for LiveHost {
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
        self.native.read_stored(key)
    }

    fn write_stored(&self, key: &str, value: &str) {
        self.native.write_stored(key, value);
    }

    fn remove_stored(&self, key: &str) {
        self.native.remove_stored(key);
    }

    fn open_link(&self, address: &str, _: &mut App) {
        self.links.borrow_mut().push(address.to_owned());
    }

    fn request(&self, request: Request) -> LocalFuture<Answer> {
        self.requests.borrow_mut().push(request.clone());
        let path = own_path(&request.path).to_owned();
        // The server has it from here on, whoever waits for the answer.
        let answer = self.native.request(request);
        if self.deferred.borrow().contains(&path.as_str()) {
            let (reply, answered) = channel();
            self.parked.borrow_mut().push(Parked {
                path,
                answer,
                reply,
            });
            let gone = || RequestError::Unreachable("the test ended".to_owned());
            return Box::pin(async move { answered.await.unwrap_or_else(|_| Err(gone())) });
        }
        let answer = self.wait(&path, answer);
        let lost = {
            let mut lost = self.lost.borrow_mut();
            let next = lost.iter().position(|lost| *lost == path);
            next.map(|next| lost.remove(next))
        };
        if lost.is_some() {
            let gone = RequestError::Unreachable(LOST_ANSWER.to_owned());
            return Box::pin(std::future::ready(Err(gone)));
        }
        Box::pin(std::future::ready(answer))
    }

    fn events(&self, path: &str) -> EventFeed {
        self.opened.set(self.opened.get() + 1);
        self.stream.replace(Some(self.native.events(path)));
        let (interface, events) = unbounded();
        self.interface.replace(Some(interface));
        EventFeed::new(events, ())
    }

    fn picture(
        &self,
        source: PictureSource,
    ) -> LocalFuture<Result<Arc<RenderImage>, PictureError>> {
        let picture = self.wait("a picture", self.native.picture(source));
        Box::pin(std::future::ready(picture))
    }

    fn save(&self, download: Download, _: &mut App) {
        self.saved.borrow_mut().push(download);
    }
}
