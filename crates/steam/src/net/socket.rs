use std::future::Future;
use std::pin::Pin;

use tokio::sync::mpsc;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// An open connection to a CM, as two channels of whole binary frames.
/// Dropping it closes the connection; `incoming` ends when the other side closes.
pub struct CmSocket {
    /// Which CM this is, for [`CmConnector::avoid`].
    pub endpoint: String,
    pub outgoing: mpsc::UnboundedSender<Vec<u8>>,
    pub incoming: mpsc::UnboundedReceiver<Vec<u8>>,
}

impl CmSocket {
    /// Two connected ends: ours, and the far end that a transport (or a test) drives.
    #[must_use]
    pub fn pair(endpoint: impl Into<String>) -> (Self, Self) {
        let endpoint = endpoint.into();
        let (outgoing, far_incoming) = mpsc::unbounded_channel();
        let (far_outgoing, incoming) = mpsc::unbounded_channel();
        let far = Self {
            endpoint: endpoint.clone(),
            outgoing: far_outgoing,
            incoming: far_incoming,
        };
        (
            Self {
                endpoint,
                outgoing,
                incoming,
            },
            far,
        )
    }
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum ConnectError {
    #[error("Could not get the list of Steam servers: {0}")]
    Directory(String),
    #[error("No Steam servers available")]
    NoServers,
    #[error("Connecting to Steam timed out")]
    TimedOut,
    #[error("Could not connect to Steam: {0}")]
    Socket(String),
}

/// Opens connections to CMs. The real one is [`super::WebSocketConnector`].
pub trait CmConnector: Send + Sync {
    /// `cell_id` is the region Steam gave us at the last logon, or 0.
    fn connect(&self, cell_id: u32) -> BoxFuture<'_, Result<CmSocket, ConnectError>>;

    /// Called when a CM dropped us before the logon finished, so the next try goes elsewhere.
    fn avoid(&self, endpoint: &str);
}
