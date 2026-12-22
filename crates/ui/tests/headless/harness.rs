use futures::channel::mpsc::{UnboundedSender, unbounded};
use futures::executor::block_on;
use gpui::{
    App, Bounds, Modifiers, Pixels, Point, RenderImage, Size, TestAppContext, VisualContext,
    VisualTestContext, px, size,
};
use oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AppSnapshot, AuthStatus};
use oi_server::config::{ServerSettings, env};
use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};
use oi_ui::app::prepare;
use oi_ui::components::app_shell::Shell;
use oi_ui::platform::native::{NativeHost, RunningServer};
use oi_ui::platform::{
    Download, EventFeed, Host, LocalFuture, PictureError, PictureSource, Request, RequestError,
    StreamEvent,
};
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};
use tempfile::TempDir;

pub const MAIN: &str = "76561198000000001";
pub const TRADE: &str = "76561198000000002";
pub const DESKTOP: (f32, f32) = (1440.0, 2400.0);
pub const PHONE: (f32, f32) = (390.0, 5200.0);
const PATIENCE: Duration = Duration::from_secs(20);

/// A server on a scenario of the fixture, with a data folder of its own.
pub struct Fixture {
    server: RunningServer,
    data_dir: TempDir,
}

impl Fixture {
    pub fn start(scenario: &str) -> Self {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/parity");
        let data_dir = tempfile::tempdir().unwrap();
        write_data_dir(&directory, scenario, data_dir.path(), "").unwrap();
        let own = data_dir.path().to_str().unwrap();
        let settings =
            ServerSettings::read(|name| (name == env::DATA_DIR).then(|| own.to_owned())).unwrap();
        let upstreams = upstreams(&directory, scenario, CLOCK_MS).unwrap();
        let server = RunningServer::start(settings, upstreams).unwrap();
        Self { server, data_dir }
    }

    /// The host the desktop app uses, with its settings in this test's folder.
    pub fn native_host(&self) -> Rc<dyn Host> {
        let settings = self.data_dir.path().join("ui.json");
        NativeHost::shared(self.server.address, self.server.handle(), settings)
    }
}

/// What a request gets instead of the server's answer.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Answers {
    FromServer,
    Never,
    Failure,
}

/// The desktop's host with a fixed time in UTC. GPUI's test scheduler accepts work from its own
/// thread only, so answers are waited for on the spot, and the live connection is the test's to
/// drive.
pub struct TestHost {
    server: Rc<dyn Host>,
    stream: RefCell<Option<UnboundedSender<StreamEvent>>>,
    streams_opened: Cell<usize>,
    pub answers: Cell<Answers>,
    pub posted: RefCell<Vec<Request>>,
    pub saved: RefCell<Vec<Download>>,
}

impl TestHost {
    fn send(&self, event: StreamEvent) {
        let stream = self.stream.borrow();
        stream.as_ref().unwrap().unbounded_send(event).unwrap();
    }

    pub fn streams_opened(&self) -> usize {
        self.streams_opened.get()
    }

    pub fn drop_stream(&self) {
        self.send(StreamEvent::Dropped { closed: true });
    }

    pub fn send_text(&self, text: &str) {
        self.send(StreamEvent::Message(text.to_owned()));
    }

    pub fn state(&self) -> AppSnapshot {
        let request = Request {
            path: storage_api::STATE.to_owned(),
            body: None,
        };
        serde_json::from_str(&block_on(self.server.request(request)).unwrap()).unwrap()
    }

    pub fn send_state(&self, state: &AppSnapshot) {
        self.send_text(&serde_json::to_string(state).unwrap());
    }

    /// The accounts connect in the background once the server runs.
    fn settled_state(&self) -> AppSnapshot {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let state = self.state();
            let mut accounts = state.accounts.iter();
            if accounts.all(|account| account.snapshot.auth.status() == AuthStatus::Ready) {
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

    fn prefers_reduced_motion(&self) -> bool {
        true
    }

    fn read_stored(&self, key: &str) -> Option<String> {
        self.server.read_stored(key)
    }

    fn write_stored(&self, key: &str, value: &str) {
        self.server.write_stored(key, value);
    }

    fn request(&self, request: Request) -> LocalFuture<Result<String, RequestError>> {
        if request.body.is_some() {
            self.posted.borrow_mut().push(request.clone());
        }
        match self.answers.get() {
            Answers::Never => Box::pin(std::future::pending()),
            Answers::Failure => Box::pin(std::future::ready(Err(RequestError::refused(
                500,
                r#"{"error":"The price list is unreadable"}"#,
            )))),
            Answers::FromServer => {
                let answer = block_on(self.server.request(request));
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

    fn picture(&self, _: PictureSource) -> LocalFuture<Result<Arc<RenderImage>, PictureError>> {
        Box::pin(std::future::pending())
    }

    fn save(&self, download: Download, _: &mut App) {
        self.saved.borrow_mut().push(download);
    }

    fn reload(&self) {}
}

/// The app in a window.
pub struct Screen {
    pub host: Rc<TestHost>,
    pub cx: &'static mut VisualTestContext,
    _fixture: Fixture,
}

pub struct Start<'a> {
    pub scenario: &'a str,
    pub account: &'a str,
    pub window: (f32, f32),
}

impl Default for Start<'_> {
    fn default() -> Self {
        Self {
            scenario: "main",
            account: MAIN,
            window: DESKTOP,
        }
    }
}

impl Screen {
    /// Before the server has said anything.
    pub fn waiting(start: &Start<'_>, cx: &mut TestAppContext) -> Self {
        let fixture = Fixture::start(start.scenario);
        let host = Rc::new(TestHost {
            server: fixture.native_host(),
            stream: RefCell::default(),
            streams_opened: Cell::default(),
            answers: Cell::new(Answers::FromServer),
            posted: RefCell::default(),
            saved: RefCell::default(),
        });
        host.write_stored(SELECTED_ACCOUNT_STORAGE_KEY, start.account);
        let shared: Rc<dyn Host> = host.clone();
        cx.update(|cx| prepare(shared, Vec::new(), cx));
        let (_, window) = cx.add_window_view(Shell::new);
        // The window belongs to the test's context, which outlives the screen.
        let cx = VisualTestContext::from_window(window.window_handle(), window).into_mut();
        let mut screen = Self {
            host,
            cx,
            _fixture: fixture,
        };
        screen.resize(start.window);
        screen
    }

    /// With the accounts connected and the page's data drawn.
    pub fn open(start: &Start<'_>, cx: &mut TestAppContext) -> Self {
        let mut screen = Self::waiting(start, cx);
        let state = screen.host.settled_state();
        screen.show(&state);
        screen
    }

    pub fn settled_state(&self) -> AppSnapshot {
        self.host.settled_state()
    }

    pub fn show(&mut self, state: &AppSnapshot) {
        self.host.send_state(state);
        self.settle();
    }

    /// Lets everything that can run finish, and draws the outcome.
    pub fn settle(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    pub fn resize(&mut self, (width, height): (f32, f32)) {
        let new_size: Size<Pixels> = size(px(width), px(height));
        self.cx.simulate_resize(new_size);
        self.settle();
    }

    /// Where `text` is drawn. Of several, the one drawn last.
    pub fn find(&mut self, text: &str) -> Option<Bounds<Pixels>> {
        // GPUI wants a name that lives for ever, and a test's few are cheap.
        let selector = Box::leak(format!("text:{text}").into_boxed_str());
        self.cx.debug_bounds(selector)
    }

    pub fn at(&mut self, text: &str) -> Bounds<Pixels> {
        self.find(text)
            .unwrap_or_else(|| panic!("{text:?} is not on screen"))
    }

    #[track_caller]
    pub fn shows(&mut self, texts: &[&str]) {
        let missing: Vec<_> = texts
            .iter()
            .filter(|text| self.find(text).is_none())
            .collect();
        assert!(missing.is_empty(), "not on screen: {missing:?}");
    }

    #[track_caller]
    pub fn hides(&mut self, texts: &[&str]) {
        let present: Vec<_> = texts
            .iter()
            .filter(|text| self.find(text).is_some())
            .collect();
        assert!(present.is_empty(), "still on screen: {present:?}");
    }

    pub fn click(&mut self, text: &str) {
        let place = self.at(text).center();
        self.click_at(place);
    }

    pub fn click_at(&mut self, place: Point<Pixels>) {
        self.cx.simulate_click(place, Modifiers::none());
        self.settle();
    }

    pub fn hover(&mut self, place: Point<Pixels>) {
        self.cx.simulate_mouse_move(place, None, Modifiers::none());
        self.settle();
    }

    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.settle();
    }

    pub fn wait(&mut self, time: Duration) {
        self.cx.executor().advance_clock(time);
        self.settle();
    }
}
