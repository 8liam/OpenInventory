//! The app as a user has it: the window, the server behind it and the data folder under both.

use super::host::LiveHost;
use super::world::World;
use crate::harness::{DESKTOP, Probe};
use gpui::{TestAppContext, point, px, size};
use oi_core::storage::config::remote_data::REVISION_DEBOUNCE;
use oi_core::storage::types::AppSnapshot;
use oi_ui::app::prepare;
use oi_ui::components::app_shell::Shell;
use oi_ui::components::text::take_named;
use oi_ui::platform::{Host, NativeHost, RunningServer};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use std::time::Duration;

pub struct Running {
    pub world: World,
    pub host: Rc<LiveHost>,
    probe: Probe,
    server: RunningServer,
}

impl Deref for Running {
    type Target = Probe;

    fn deref(&self) -> &Probe {
        &self.probe
    }
}

impl DerefMut for Running {
    fn deref_mut(&mut self) -> &mut Probe {
        &mut self.probe
    }
}

impl Running {
    /// Starts the app on the world's data folder and waits for its first picture of the accounts.
    pub fn start(world: World, cx: &mut TestAppContext) -> Self {
        let server = RunningServer::start(world.settings(), world.upstreams(), || {}).unwrap();
        let host = Rc::new(LiveHost::new(NativeHost::shared(&server)));
        host.set_witness(world.witness());
        let shared: Rc<dyn Host> = host.clone();
        cx.update(|cx| {
            cx.set_reduce_motion(true);
            prepare(shared, Vec::new(), cx);
        });
        let shell = cx.open_window(size(px(DESKTOP.0), px(DESKTOP.1)), Shell::new);
        let mut running = Self {
            world,
            host,
            probe: Probe::new(shell.into(), cx),
            server,
        };
        running.settle();
        running.sync();
        running
    }

    /// Closes the window and stops the server, as quitting does. The data folder stays.
    pub fn quit(mut self) -> World {
        self.probe.cx.update(|window, _| window.remove_window());
        self.probe.cx.run_until_parked();
        self.host.hang_up();
        self.server.stop();
        self.world
    }

    /// Quits and starts again on the same data folder.
    pub fn restart(self, cx: &mut TestAppContext) -> Self {
        Self::start(self.quit(), cx)
    }

    /// Ends the server as a bug in it would, and tells the interface that the connection is gone.
    pub fn crash_server(&mut self) {
        self.server.crash();
        while self.host.pass_on().is_some() {}
        self.settle();
    }

    /// Draws what the server has to say by now, and lets the pages fetch what changed with it.
    #[track_caller]
    pub fn sync(&mut self) -> AppSnapshot {
        let state = self.host.catch_up();
        self.settle();
        // A page waits this long after a change before it asks again.
        self.probe
            .wait(REVISION_DEBOUNCE + Duration::from_millis(100));
        state
    }

    /// Draws every state the server sends until one is `wanted`.
    #[track_caller]
    pub fn until(&mut self, wanted: impl Fn(&AppSnapshot) -> bool) -> AppSnapshot {
        let state = self.host.until(wanted);
        self.settle();
        self.probe
            .wait(REVISION_DEBOUNCE + Duration::from_millis(100));
        state
    }

    /// Clicks on `text` and draws what came of it.
    #[track_caller]
    pub fn click(&mut self, text: &str) {
        self.probe.click(text);
        self.sync();
    }

    /// Opens the Items page from the sidebar. Its name is on the dashboard too, so the entry is
    /// found by its neighbours: it is the one above Storage.
    #[track_caller]
    pub fn open_items(&mut self) {
        let storage = self.probe.at("Storage").center();
        let cases = self.probe.at("Cases").center();
        let items = point(storage.x, storage.y - (cases.y - storage.y));
        self.probe.click_at(items);
        self.sync();
    }

    /// Presses and lets go of `key`, and draws what came of it.
    #[track_caller]
    pub fn strike(&mut self, key: &str) {
        self.probe.strike(key);
        self.sync();
    }

    /// As [`click`](Self::click), without waiting for the server: something is being held.
    pub fn click_only(&mut self, text: &str) {
        self.probe.click(text);
    }

    /// Hands over the answer to a deferred request and draws what came of it.
    #[track_caller]
    pub fn finish(&mut self, path: &str) {
        let _ = self.host.finish(path);
        self.settle();
        self.sync();
    }

    #[track_caller]
    pub fn shows(&mut self, texts: &[&str]) {
        let missing: Vec<_> = texts
            .iter()
            .filter(|text| self.probe.find(text).is_none())
            .collect();
        assert!(
            missing.is_empty(),
            "not on screen: {missing:?}\n{}",
            self.report()
        );
    }

    #[track_caller]
    pub fn hides(&mut self, texts: &[&str]) {
        let present: Vec<_> = texts
            .iter()
            .filter(|text| self.probe.find(text).is_some())
            .collect();
        assert!(
            present.is_empty(),
            "still on screen: {present:?}\n{}",
            self.report()
        );
    }

    fn steam_log(&self) -> Vec<String> {
        if self.world.is_wired() {
            self.world.wire().log()
        } else {
            self.world.steam.log()
        }
    }

    /// What a failed test wants to know besides the text it missed.
    fn report(&mut self) -> String {
        take_named();
        self.settle();
        let mut drawn = take_named();
        drawn.dedup();
        let state = self.host.shown();
        let accounts = state.iter().flat_map(|state| &state.accounts);
        let accounts: Vec<_> = accounts
            .map(|account| (&account.account.steam_id, &account.snapshot.auth))
            .collect();
        let requests = self.host.requests.borrow();
        let paths: Vec<_> = requests.iter().map(|request| &request.path).collect();
        format!(
            "on screen: {drawn:?}\naccounts: {accounts:?}\nlogin: {:?}\nrequests: {paths:?}\nSteam was asked: {:?}",
            state.as_ref().map(|state| &state.login),
            self.steam_log()
        )
    }
}
