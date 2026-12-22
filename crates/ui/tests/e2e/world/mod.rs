//! Everything outside the app: Steam, the web and the data folder. The app under test is real;
//! this is all that is made up.

mod sign_in;
mod steam;
mod tap;
mod web;
mod wire;

pub use sign_in::{APPROVE, Qr};
pub use tap::{PATIENCE, Tap};
pub use web::Web;
pub use wire::Wire;

use oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY;
use oi_server::Upstreams;
use oi_server::config::{ServerSettings, env};
use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};
use oi_steam::accounts::SESSIONS_DIR;
use oi_steam::accounts::SavedSession;
use rusqlite::Connection;
use rusqlite::types::Value;
use serde_json::Value as Json;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use steam::TappedSteam;
use tempfile::TempDir;

pub const MAIN: &str = "76561198000000001";
pub const TRADE: &str = "76561198000000002";
pub const ADDED: &str = "76561198000000003";

/// Which accounts Steam has. Any of them can sign in, whatever the data folder knows.
const ACCOUNTS: &str = "main";
pub const DATABASE: &str = "openinventory.db";
/// Where the app keeps what the React app kept in the browser.
pub const CHOICES: &str = "app-settings.json";

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/parity")
}

fn read(file: &str) -> Json {
    let text = std::fs::read_to_string(fixture().join(file)).unwrap();
    serde_json::from_str(&text).unwrap()
}

pub struct World {
    pub steam: Arc<Tap>,
    pub qr: Arc<Qr>,
    pub web: Arc<Web>,
    sessions: HashMap<String, SavedSession>,
    /// Set when Steam is the one that speaks the wire format, under the real gateway.
    wire: Option<Arc<Wire>>,
    /// The fixture's scenario the made-up Steam acts out.
    acting: &'static str,
    data: TempDir,
}

impl World {
    /// A computer the app has never run on.
    pub fn fresh() -> Self {
        let code = read("scenarios.json")[ACCOUNTS]["loginStart"]["qrSvg"].clone();
        let accounts: HashMap<String, Json> = serde_json::from_value(read("gateway.json")).unwrap();
        let sessions = accounts.into_iter().map(|(steam_id, account)| {
            let session = serde_json::from_value(account["session"].clone()).unwrap();
            (steam_id, session)
        });
        let tap = Arc::new(Tap::default());
        let files = upstreams(&fixture(), ACCOUNTS, CLOCK_MS).unwrap().http;
        Self {
            qr: Arc::new(Qr::new(Arc::clone(&tap), code.as_str().unwrap().to_owned())),
            steam: tap,
            web: Arc::new(Web::new(files)),
            sessions: sessions.collect(),
            wire: None,
            acting: ACCOUNTS,
            data: tempfile::tempdir().unwrap(),
        }
    }

    /// A computer on which the recorded account is signed in and holds `items`. The real gateway
    /// talks to a Steam and a Game Coordinator that answer in the wire format.
    pub fn wired(items: Vec<crate::items::Item>) -> Self {
        let mut world = Self::fresh();
        wire::save_login(world.data_dir());
        world.wire = Some(Arc::new(Wire::new(items)));
        world
    }

    /// The Steam of [`wired`](Self::wired).
    pub fn wire(&self) -> &Wire {
        self.wire.as_deref().unwrap()
    }

    /// What Steam was asked so far, for whoever has no hold of this world.
    pub fn witness(&self) -> impl Fn() -> Vec<String> + 'static {
        let (wire, tap) = (self.wire.clone(), Arc::clone(&self.steam));
        move || wire.as_ref().map_or_else(|| tap.log(), |wire| wire.log())
    }

    pub fn is_wired(&self) -> bool {
        self.wire.is_some()
    }

    /// A computer on which the accounts of `scenario` are signed in, with their history.
    pub fn with_data(scenario: &str) -> Self {
        let world = Self::fresh();
        write_data_dir(&fixture(), scenario, world.data_dir(), "").unwrap();
        world
    }

    /// As [`viewing`](Self::viewing), with Steam in the state `scenario` describes too: units that
    /// still load, say.
    pub fn acting(scenario: &'static str, account: &str) -> Self {
        let mut world = Self::viewing(scenario, account);
        world.acting = scenario;
        world
    }

    pub fn data_dir(&self) -> &Path {
        self.data.path()
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.data.path().join(name)
    }

    /// The accounts with a saved login on the disk, in order.
    pub fn saved_logins(&self) -> Vec<String> {
        let Ok(files) = std::fs::read_dir(self.file(SESSIONS_DIR)) else {
            return Vec::new();
        };
        let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
        let mut accounts: Vec<_> = names
            .filter_map(|name| name.strip_suffix(".json").map(str::to_owned))
            .collect();
        accounts.sort();
        accounts
    }

    /// The first column of what `query` finds in the database, as text.
    pub fn column(&self, query: &str) -> Vec<String> {
        let database = Connection::open(self.file(DATABASE)).unwrap();
        let mut statement = database.prepare(query).unwrap();
        let rows = statement
            .query_map([], |row| row.get::<_, Value>(0))
            .unwrap();
        let text = |value: Value| match value {
            Value::Null => "null".to_owned(),
            Value::Integer(number) => number.to_string(),
            Value::Real(number) => number.to_string(),
            Value::Text(text) => text,
            Value::Blob(_) => "blob".to_owned(),
        };
        rows.map(|row| text(row.unwrap())).collect()
    }

    /// Changes the database while the app is not running.
    pub fn change_database(&self, statements: &str) {
        let database = Connection::open(self.file(DATABASE)).unwrap();
        database.execute_batch(statements).unwrap();
    }

    /// What the app keeps of the user's choices, by key.
    pub fn choices(&self) -> BTreeMap<String, String> {
        let text = std::fs::read_to_string(self.file(CHOICES)).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    /// Stores a choice as the app would have, before it starts.
    pub fn choose(&self, key: &str, value: &str) {
        let mut choices = self.choices();
        choices.insert(key.to_owned(), value.to_owned());
        let text = serde_json::to_string_pretty(&choices).unwrap();
        std::fs::write(self.file(CHOICES), text).unwrap();
    }

    /// The accounts of `scenario` signed in, and `account` (or all of them) in view.
    pub fn viewing(scenario: &str, account: &str) -> Self {
        let world = Self::with_data(scenario);
        world.choose(SELECTED_ACCOUNT_STORAGE_KEY, account);
        world
    }

    pub fn settings(&self) -> ServerSettings {
        let own = self.data.path().to_str().unwrap().to_owned();
        ServerSettings::read(|name| (name == env::DATA_DIR).then(|| own.clone())).unwrap()
    }

    /// What a server that starts now is connected to.
    pub fn upstreams(&self) -> Upstreams {
        let fixture = upstreams(&fixture(), self.acting, CLOCK_MS).unwrap();
        if let Some(wire) = &self.wire {
            return Upstreams {
                http: self.web.clone(),
                steam: Arc::new(wire::WireSteam(Arc::clone(wire))),
                ..fixture
            };
        }
        Upstreams {
            http: self.web.clone(),
            steam: Arc::new(TappedSteam {
                fixture: fixture.steam,
                tap: Arc::clone(&self.steam),
                qr: Arc::clone(&self.qr),
                sessions: self.sessions.clone(),
            }),
            ..fixture
        }
    }
}
