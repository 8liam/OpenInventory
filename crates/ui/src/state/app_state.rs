use super::Route;
use super::accounts::{Scope, is_ready, single_account_label};
use super::actions::{AccountAction, ActionState};
use super::cache::Cache;
use super::post::post;
use super::sign_in::SignInOutcome;
use crate::platform::{StreamEvent, host};
use crate::theme::{Theme, is_dark};
use futures::StreamExt;
use gpui::{App, Context, EntityId, FocusHandle, SharedString, Task, WindowAppearance};
use oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY;
use oi_core::items::view_mode::{DEFAULT_VIEW_MODE, ItemViewMode, VIEW_MODE_STORAGE_KEY};
use oi_core::settings::config::SETTINGS_STORAGE_KEY;
use oi_core::settings::parse::parse_stored_settings;
use oi_core::settings::tabs_config::{DEFAULT_SETTINGS_TAB, SettingsTab};
use oi_core::settings::types::Settings;
use oi_core::storage::config::{STREAM_RECONNECT_DELAYS, storage_api};
use oi_core::storage::types::{AccountState, AppSnapshot, AuthStatus, SnapshotConnection};
use oi_core::theme::resolve_color_scheme;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// A refresh that failed while its earlier data stays on screen.
#[derive(Clone)]
pub struct StaleLoad {
    /// Whose data it is.
    pub key: EntityId,
    /// When the data on screen arrived (epoch ms).
    pub last_success_at: i64,
    /// Fetches again at once without blanking what is on screen.
    pub refresh: Rc<dyn Fn(&mut App)>,
}

/// What every page shares. There is one, and the views watch it.
pub struct AppState {
    /// `None` until the server's first push; before that "signed out" is a guess, not a fact.
    pub(super) snapshot: Option<AppSnapshot>,
    connection: SnapshotConnection,
    last_snapshot_at: Option<i64>,
    attempts: usize,
    /// How often the live connection came back.
    reconnections: u64,
    stream: Option<Task<()>>,
    reconnect: Option<Task<()>>,
    stale_loads: Vec<StaleLoad>,
    /// Accounts the server has been asked to connect.
    asked: HashSet<String>,
    selected_account: Option<String>,
    settings: Settings,
    item_view: ItemViewMode,
    prefers_dark: bool,
    route: Route,
    items_search: SharedString,
    settings_tab: SettingsTab,
    visible: bool,
    /// The banners about running moves. They take the focus when a move starts and what started it
    /// goes away.
    transfer_status: FocusHandle,
    pub(super) sign_in_outcome: Option<SignInOutcome>,
    pub(super) cache: Cache,
    pub(super) actions: HashMap<(AccountAction, String), ActionState>,
}

impl AppState {
    /// Reads the stored choices, applies the theme and opens the live connection.
    pub fn new(appearance: WindowAppearance, cx: &mut Context<Self>) -> Self {
        let host = host(cx);
        let mut state = Self {
            snapshot: None,
            connection: SnapshotConnection::Connecting,
            last_snapshot_at: None,
            attempts: 0,
            reconnections: 0,
            stream: None,
            reconnect: None,
            stale_loads: Vec::new(),
            asked: HashSet::new(),
            selected_account: host.read_stored(SELECTED_ACCOUNT_STORAGE_KEY),
            settings: parse_stored_settings(host.read_stored(SETTINGS_STORAGE_KEY).as_deref()),
            item_view: host
                .read_stored(VIEW_MODE_STORAGE_KEY)
                .and_then(|stored| ItemViewMode::parse(&stored))
                .unwrap_or(DEFAULT_VIEW_MODE),
            prefers_dark: false,
            route: Route::default(),
            items_search: SharedString::default(),
            settings_tab: DEFAULT_SETTINGS_TAB,
            visible: true,
            transfer_status: cx.focus_handle(),
            sign_in_outcome: None,
            cache: Cache::default(),
            actions: HashMap::new(),
        };
        state.set_appearance(appearance, cx);
        state.open_stream(cx);
        state
    }

    pub fn received(&self) -> bool {
        self.snapshot.is_some()
    }

    pub fn accounts(&self) -> &[AccountState] {
        self.snapshot
            .as_ref()
            .map_or(&[], |snapshot| &snapshot.accounts)
    }

    pub fn connection(&self) -> SnapshotConnection {
        self.connection
    }

    pub fn is_reconnecting(&self) -> bool {
        self.connection == SnapshotConnection::Reconnecting
    }

    pub fn last_snapshot_at(&self) -> Option<i64> {
        self.last_snapshot_at
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Changes settings, stores them and applies them at once:
    /// `app.change_settings(|settings| settings.currency = currency, cx)`.
    pub fn change_settings(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        change(&mut self.settings);
        match serde_json::to_string(&self.settings) {
            Ok(stored) => host(cx).write_stored(SETTINGS_STORAGE_KEY, &stored),
            Err(error) => tracing::error!(%error, "the settings were not stored"),
        }
        self.apply_theme(cx);
        cx.notify();
    }

    /// Everything the Settings page can change, back to how it started.
    pub fn reset_settings(&mut self, cx: &mut Context<Self>) {
        self.change_settings(|settings| *settings = Settings::default(), cx);
        self.set_item_view(DEFAULT_VIEW_MODE, cx);
    }

    /// List or grid: one choice for Items and Storage.
    pub fn item_view(&self) -> ItemViewMode {
        self.item_view
    }

    pub fn set_item_view(&mut self, mode: ItemViewMode, cx: &mut Context<Self>) {
        self.item_view = mode;
        host(cx).write_stored(VIEW_MODE_STORAGE_KEY, mode.as_str());
        cx.notify();
    }

    pub fn currency(&self) -> &'static str {
        self.settings.currency.as_str()
    }

    pub fn route(&self) -> Route {
        self.route
    }

    pub fn open(&mut self, route: Route, cx: &mut Context<Self>) {
        self.route = route;
        self.items_search = SharedString::default();
        self.settings_tab = DEFAULT_SETTINGS_TAB;
        cx.notify();
    }

    /// Opens Items with `search` filled in.
    pub fn open_items(&mut self, search: SharedString, cx: &mut Context<Self>) {
        self.route = Route::Items;
        self.items_search = search;
        cx.notify();
    }

    /// What the link that opened Items wants searched for; empty without one. Typing does not
    /// change it, so the page starts with it and takes it again when it differs from the last one
    /// it took.
    pub fn items_search(&self) -> &SharedString {
        &self.items_search
    }

    pub fn transfer_status_focus(&self) -> &FocusHandle {
        &self.transfer_status
    }

    /// Opens Settings at one of its categories.
    pub fn open_settings(&mut self, tab: SettingsTab, cx: &mut Context<Self>) {
        self.route = Route::Settings;
        self.settings_tab = tab;
        cx.notify();
    }

    pub fn settings_tab(&self) -> SettingsTab {
        self.settings_tab
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        self.visible = visible;
        cx.notify();
    }

    /// Follows the system's light or dark, when the settings say so.
    pub fn set_appearance(&mut self, appearance: WindowAppearance, cx: &mut Context<Self>) {
        self.prefers_dark = is_dark(appearance);
        self.apply_theme(cx);
    }

    fn apply_theme(&self, cx: &mut App) {
        let scheme = resolve_color_scheme(self.settings.color_scheme, self.prefers_dark);
        Theme::new(self.settings.palette, scheme).apply(cx);
    }

    /// Which account(s) are in view; `None` when there are none.
    pub fn scope(&self) -> Option<Scope> {
        Scope::resolve(self.selected_account.as_deref(), self.accounts())
    }

    pub fn scoped_accounts(&self) -> Vec<&AccountState> {
        let scope = self.scope();
        self.accounts()
            .iter()
            .filter(|account| scope.as_ref().is_some_and(|scope| scope.covers(account)))
            .collect()
    }

    pub fn single_account_label(&self) -> Option<SharedString> {
        let label = single_account_label(self.scope().as_ref(), self.accounts())?;
        Some(label.to_owned().into())
    }

    pub fn is_loading_units(&self) -> bool {
        let mut accounts = self.scoped_accounts().into_iter();
        accounts.any(|account| account.snapshot.loading_units)
    }

    pub fn has_ready_account(&self) -> bool {
        self.scoped_accounts().into_iter().any(is_ready)
    }

    /// Changes whenever the data of an account in view does.
    pub fn revision(&self) -> u64 {
        let accounts = self.scoped_accounts();
        let accounts = accounts.iter().map(|account| account.snapshot.revision);
        self.earlier_connections() + accounts.sum::<u64>()
    }

    /// Another server counts its revisions from the start and may arrive at the one the pages have
    /// data of. With this added a revision belongs to one connection.
    fn earlier_connections(&self) -> u64 {
        self.reconnections << u32::BITS
    }

    /// Changes whenever anything the server pushed does, whichever account is in view.
    pub fn global_revision(&self) -> u64 {
        let accounts = self.accounts().iter();
        let accounts: u64 = accounts.map(|account| account.snapshot.revision).sum();
        let app = self.snapshot.as_ref().map_or(0, |app| app.revision);
        self.earlier_connections() + accounts + app
    }

    /// `path` with the `account=` the API requires; `None` without an account to ask about.
    pub fn scoped_path(&self, path: &str) -> Option<String> {
        Some(self.scope()?.as_scope().scoped_path(path))
    }

    /// Looks at one account, or at every one with `ALL_ACCOUNTS`.
    pub fn select_account(&mut self, id: &str, cx: &mut Context<Self>) {
        self.selected_account = Some(id.to_owned());
        host(cx).write_stored(SELECTED_ACCOUNT_STORAGE_KEY, id);
        self.connect_idle_accounts(cx);
        cx.notify();
    }

    fn open_stream(&mut self, cx: &mut Context<Self>) {
        let mut events = host(cx).events(storage_api::EVENTS);
        self.stream = Some(cx.spawn(async move |this, cx| {
            while let Some(event) = events.next().await {
                let handled = this.update(cx, |this, cx| this.on_event(event, cx));
                if handled.is_err() {
                    break;
                }
            }
        }));
    }

    /// Drops the current stream and opens a new one.
    pub fn retry_connection(&mut self, cx: &mut Context<Self>) {
        self.reconnect = None;
        self.attempts = 0;
        self.connection = if self.received() {
            SnapshotConnection::Reconnecting
        } else {
            SnapshotConnection::Connecting
        };
        self.open_stream(cx);
        cx.notify();
    }

    fn on_event(&mut self, event: StreamEvent, cx: &mut Context<Self>) {
        match event {
            StreamEvent::Message(message) => self.receive(&message, cx),
            StreamEvent::Dropped => self.lose_stream(cx),
        }
        cx.notify();
    }

    fn receive(&mut self, message: &str, cx: &mut Context<Self>) {
        let snapshot = match serde_json::from_str::<AppSnapshot>(message) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                // Both ends are in this program, so this is a bug in it. Say that there is no
                // connection instead of waiting for ever.
                tracing::error!(%error, "the server's state is unreadable");
                if !self.received() {
                    self.connection = SnapshotConnection::Disconnected;
                }
                return;
            }
        };
        self.last_snapshot_at = Some(host(cx).now_ms());
        self.attempts = 0;
        self.reconnect = None;
        if self.is_reconnecting() {
            self.reconnections += 1;
        }
        self.connection = SnapshotConnection::Open;
        if snapshot.accounts.is_empty() {
            self.cache.clear();
        }
        self.forget_solved_failures(&snapshot);
        self.snapshot = Some(snapshot);
        self.connect_idle_accounts(cx);
    }

    fn lose_stream(&mut self, cx: &mut Context<Self>) {
        // Before any data, the first-load screen reports the failure and offers Retry.
        if !self.received() {
            self.connection = SnapshotConnection::Disconnected;
            return;
        }
        // After that the last snapshot stays on screen under a "reconnecting" banner.
        self.connection = SnapshotConnection::Reconnecting;
        self.schedule_reconnect(cx);
    }

    fn schedule_reconnect(&mut self, cx: &mut Context<Self>) {
        let last = STREAM_RECONNECT_DELAYS.len() - 1;
        let wait = STREAM_RECONNECT_DELAYS[self.attempts.min(last)];
        self.attempts += 1;
        let timer = cx.background_executor().timer(wait);
        self.reconnect = Some(cx.spawn(async move |this, cx| {
            timer.await;
            // The app may be gone by now.
            let _ = this.update(cx, |this, cx| this.open_stream(cx));
        }));
    }

    /// Accounts connect only when somebody looks at them: asks the server once for each one in
    /// view, and again with the next snapshot when that failed.
    fn connect_idle_accounts(&mut self, cx: &mut Context<Self>) {
        let idle: Vec<String> = self
            .scoped_accounts()
            .into_iter()
            .filter(|account| account.snapshot.auth.status() == AuthStatus::Idle)
            .map(|account| account.account.steam_id.clone())
            .collect();
        for account_id in idle {
            if !self.asked.insert(account_id.clone()) {
                continue;
            }
            let answer = post(storage_api::ACCOUNT_CONNECT.to_owned(), &account_id, cx);
            cx.spawn(async move |this, cx| {
                if answer.await.is_err() {
                    // The app may be gone by now.
                    let _ = this.update(cx, |this, _| this.asked.remove(&account_id));
                }
            })
            .detach();
        }
    }

    pub fn stale_loads(&self) -> &[StaleLoad] {
        &self.stale_loads
    }

    pub(super) fn mark_stale(&mut self, load: StaleLoad, cx: &mut Context<Self>) {
        self.stale_loads.retain(|known| known.key != load.key);
        self.stale_loads.push(load);
        cx.notify();
    }

    /// `key` loaded fresh data again (or went away), so it no longer counts as stale.
    pub(super) fn clear_stale(&mut self, key: EntityId, cx: &mut Context<Self>) {
        let before = self.stale_loads.len();
        self.stale_loads.retain(|load| load.key != key);
        if self.stale_loads.len() != before {
            cx.notify();
        }
    }
}
