//! The app in a window without a screen, on the server's answers to the fixture. The headless tests
//! look at what it draws, and the pictures tool takes pictures of it.

mod host;
mod placeholder;

pub use host::{Answers, TestHost};

use gpui::{
    Bounds, Context, Modifiers, Pixels, Point, Size, TestAppContext, VisualTestContext,
    WindowHandle, px, size,
};
use oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY;
use oi_core::settings::config::SETTINGS_STORAGE_KEY;
use oi_core::storage::types::AppSnapshot;
use oi_server::config::{ServerSettings, env};
use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};
use oi_ui::app::prepare;
use oi_ui::components::app_shell::Shell;
use oi_ui::platform::{Host, NativeHost, RunningServer};
use oi_ui::state::{AppState, Route};
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;
use tempfile::TempDir;

pub const MAIN: &str = "76561198000000001";
pub const TRADE: &str = "76561198000000002";
pub const DESKTOP: (f32, f32) = (1440.0, 2400.0);
pub const NARROW: (f32, f32) = (390.0, 5200.0);

/// A server on a scenario of the fixture, with a data folder of its own.
pub struct Fixture {
    server: RunningServer,
    _data_dir: TempDir,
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
        Self {
            server,
            _data_dir: data_dir,
        }
    }

    /// The host the desktop app uses, with its settings in this test's folder.
    pub fn native_host(&self) -> Rc<dyn Host> {
        NativeHost::shared(&self.server)
    }
}

/// The app in a window.
pub struct Screen {
    pub host: Rc<TestHost>,
    pub cx: VisualTestContext,
    shell: WindowHandle<Shell>,
    _fixture: Fixture,
}

pub struct Start<'a> {
    pub scenario: &'a str,
    pub account: &'a str,
    /// As the app stores them.
    pub settings: &'a str,
    pub window: (f32, f32),
}

impl Default for Start<'_> {
    fn default() -> Self {
        Self {
            scenario: "main",
            account: MAIN,
            settings: "{}",
            window: DESKTOP,
        }
    }
}

impl Screen {
    /// Before the server has said anything.
    pub fn waiting(start: &Start<'_>, cx: &mut TestAppContext) -> Self {
        let fixture = Fixture::start(start.scenario);
        let host = Rc::new(TestHost::new(fixture.native_host()));
        host.write_stored(SELECTED_ACCOUNT_STORAGE_KEY, start.account);
        host.write_stored(SETTINGS_STORAGE_KEY, start.settings);
        let shared: Rc<dyn Host> = host.clone();
        cx.update(|cx| {
            cx.set_reduce_motion(true);
            prepare(shared, Vec::new(), cx);
        });
        let (width, height) = start.window;
        let shell = cx.open_window(size(px(width), px(height)), Shell::new);
        let mut screen = Self {
            host,
            cx: VisualTestContext::from_window(shell.into(), cx),
            shell,
            _fixture: fixture,
        };
        screen.settle();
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

    /// Reads or changes what the pages share, and draws the outcome.
    pub fn app<R>(&mut self, act: impl FnOnce(&mut AppState, &mut Context<AppState>) -> R) -> R {
        let outcome = self.shell.update(&mut self.cx, |shell, _, cx| {
            let app = shell.app().clone();
            app.update(cx, act)
        });
        self.settle();
        outcome.unwrap()
    }

    pub fn open_page(&mut self, route: Route) {
        self.app(|app, cx| app.open(route, cx));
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
