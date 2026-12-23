//! Everything the server needs from outside: the time, the network and Steam.

use std::sync::Arc;

use jiff::tz::TimeZone;
use oi_steam::accounts::{
    AccountStore, CreateGateway, CreateSignIn, SavedSession, SessionStore, SteamSignIn,
};
use oi_steam::gateway::{NameOf, NowMs, RealGateway, RealGatewayOptions, StorageGateway};
use oi_steam::net::ConnectError;
use oi_steam::{CmConnector, WebSocketConnector};

use crate::clock::{Clock, SystemClock};
use crate::http::{Fetch, FetchError, HttpClient};

/// What an account's gateway is built from.
pub struct GatewayParts {
    pub store: Arc<dyn AccountStore>,
    pub sessions: SessionStore,
    pub name_of: NameOf,
    pub now: NowMs,
}

/// Where gateways and QR sign-ins come from.
pub trait SteamSource: Send + Sync + 'static {
    fn create_gateway(&self, parts: GatewayParts) -> CreateGateway;
    fn create_sign_in(&self) -> CreateSignIn;
}

struct RealSteam(Arc<dyn CmConnector>);

impl SteamSource for RealSteam {
    fn create_gateway(&self, parts: GatewayParts) -> CreateGateway {
        let connector = Arc::clone(&self.0);
        Box::new(move |session: SavedSession| {
            let gateway: Arc<dyn StorageGateway> = Arc::new(RealGateway::new(RealGatewayOptions {
                connector: Arc::clone(&connector),
                store: Arc::clone(&parts.store),
                session_file: parts.sessions.for_account(&session.steam_id)?,
                session,
                name_of: Arc::clone(&parts.name_of),
                now: Arc::clone(&parts.now),
            }));
            Ok(gateway)
        })
    }

    fn create_sign_in(&self) -> CreateSignIn {
        let connector = Arc::clone(&self.0);
        Box::new(move |on_signed_in| Arc::new(SteamSignIn::new(connector, on_signed_in)))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum UpstreamsError {
    #[error("the HTTP client could not be set up: {0}")]
    Http(#[from] FetchError),
    #[error(transparent)]
    Steam(#[from] ConnectError),
}

/// Clones share everything, so a server that is started again goes on with the same.
#[derive(Clone)]
pub struct Upstreams {
    pub clock: Arc<dyn Clock>,
    pub http: Arc<dyn Fetch>,
    /// Decides which month a case opening falls in.
    pub zone: TimeZone,
    pub steam: Arc<dyn SteamSource>,
}

impl Upstreams {
    /// The machine's clock and time zone, the internet and Steam. Connects to nothing yet.
    pub fn real() -> Result<Self, UpstreamsError> {
        Ok(Self {
            clock: Arc::new(SystemClock),
            http: Arc::new(HttpClient::new()?),
            zone: TimeZone::system(),
            steam: Arc::new(RealSteam(Arc::new(WebSocketConnector::new()?))),
        })
    }
}
