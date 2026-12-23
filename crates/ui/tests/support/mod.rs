//! The app in a window without a screen, on the server's answers to the fixture. The headless tests
//! look at what it draws, and the pictures tool takes pictures of it.

pub mod gallery;
mod host;
pub mod lists;
mod placeholder;
mod probe;
pub mod script;
mod stage;
#[path = "../../src/components/test_items.rs"]
pub mod test_items;

pub use host::{Answers, TestHost};
pub use probe::Probe;
pub use script::Rule;
pub use stage::Stage;

use gpui::{Context, TestAppContext, WindowHandle, px, size};
use oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY;
use oi_core::settings::config::SETTINGS_STORAGE_KEY;
use oi_core::storage::types::AppSnapshot;
use oi_server::config::{ServerSettings, env};
use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};
use oi_ui::app::prepare;
use oi_ui::components::app_shell::Shell;
use oi_ui::platform::{Host, NativeHost, RunningServer};
use oi_ui::state::{AppState, Route};
use std::net::SocketAddr;
use std::ops::{Deref, DerefMut};
use std::path::Path;
use std::rc::Rc;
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
        let server = RunningServer::start(settings, upstreams, || {}).unwrap();
        Self {
            server,
            _data_dir: data_dir,
        }
    }

    pub fn address(&self) -> SocketAddr {
        self.server.address()
    }

    /// The host the desktop app uses, with its settings in this test's folder.
    pub fn native_host(&self) -> Rc<dyn Host> {
        NativeHost::shared(&self.server)
    }
}

/// The app in a window.
pub struct Screen {
    pub host: Rc<TestHost>,
    probe: Probe,
    shell: WindowHandle<Shell>,
    fixture: Fixture,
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

impl Deref for Screen {
    type Target = Probe;

    fn deref(&self) -> &Probe {
        &self.probe
    }
}

impl DerefMut for Screen {
    fn deref_mut(&mut self) -> &mut Probe {
        &mut self.probe
    }
}

impl Screen {
    /// Before the server has said anything.
    pub fn waiting(start: &Start<'_>, cx: &mut TestAppContext) -> Self {
        let fixture = Fixture::start(start.scenario);
        let host = fixture.native_host();
        host.write_stored(SELECTED_ACCOUNT_STORAGE_KEY, start.account);
        host.write_stored(SETTINGS_STORAGE_KEY, start.settings);
        Self::launch(fixture, start.window, cx)
    }

    /// The app as it opens the next time, with what this one stored.
    pub fn restart(self, cx: &mut TestAppContext) -> Self {
        let mut screen = Self::launch(self.fixture, DESKTOP, cx);
        let state = screen.host.settled_state();
        screen.show(&state);
        screen
    }

    fn launch(fixture: Fixture, (width, height): (f32, f32), cx: &mut TestAppContext) -> Self {
        let host = Rc::new(TestHost::new(fixture.native_host()));
        let shared: Rc<dyn Host> = host.clone();
        cx.update(|cx| {
            cx.set_reduce_motion(true);
            prepare(shared, Vec::new(), cx);
        });
        let shell = cx.open_window(size(px(width), px(height)), Shell::new);
        let mut screen = Self {
            host,
            probe: Probe::new(shell.into(), cx),
            shell,
            fixture,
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
        let outcome = self.shell.update(&mut self.probe.cx, |shell, _, cx| {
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
}
