use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio::time::{MissedTickBehavior, interval, timeout};
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::{
    Connector, MaybeTlsStream, WebSocketStream, connect_async_tls_with_config,
};

use super::config::{CONNECT_TIMEOUT_MAX, CONNECT_TIMEOUT_MIN, MAX_SILENT_PINGS, PING_INTERVAL};
use super::directory::Directory;
use super::socket::{BoxFuture, CmConnector, CmSocket, ConnectError};
use super::tls;

type Stream = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Connects to Steam's own CMs. Share one between accounts: it remembers the server list.
pub struct WebSocketConnector {
    directory: Directory,
    tls: Arc<rustls::ClientConfig>,
    connect_timeout: Mutex<Duration>,
}

impl WebSocketConnector {
    pub fn new() -> Result<Self, ConnectError> {
        let tls = tls::client_config().map_err(|error| ConnectError::Socket(error.to_string()))?;
        let http = reqwest::Client::builder()
            .tls_backend_preconfigured(tls.clone())
            .build()
            .map_err(|error| ConnectError::Directory(error.to_string()))?;
        Ok(Self {
            directory: Directory::new(http),
            tls: Arc::new(tls),
            connect_timeout: Mutex::new(CONNECT_TIMEOUT_MIN),
        })
    }

    fn set_connect_timeout(&self, next: Duration) {
        *self
            .connect_timeout
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = next;
    }

    async fn open(&self, endpoint: String, url: &str) -> Result<CmSocket, ConnectError> {
        let limit = *self
            .connect_timeout
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let tls = Connector::Rustls(Arc::clone(&self.tls));
        let connecting = connect_async_tls_with_config(url, None, false, Some(tls));
        let Ok(connected) = timeout(limit, connecting).await else {
            self.set_connect_timeout((limit * 2).min(CONNECT_TIMEOUT_MAX));
            return Err(ConnectError::TimedOut);
        };
        let (stream, _) = connected.map_err(|error| {
            self.directory.avoid(&endpoint);
            ConnectError::Socket(error.to_string())
        })?;
        self.set_connect_timeout(CONNECT_TIMEOUT_MIN);
        let (near, far) = CmSocket::pair(endpoint);
        tokio::spawn(pump(stream, far));
        Ok(near)
    }
}

impl CmConnector for WebSocketConnector {
    fn connect(&self, cell_id: u32) -> BoxFuture<'_, Result<CmSocket, ConnectError>> {
        Box::pin(async move {
            let random = getrandom::u32().unwrap_or_default();
            let endpoint = self.directory.pick(cell_id, random).await?;
            tracing::debug!(endpoint, "connecting to a Steam CM");
            let url = format!("wss://{endpoint}/cmsocket/");
            self.open(endpoint, &url).await
        })
    }

    fn avoid(&self, endpoint: &str) {
        self.directory.avoid(endpoint);
    }
}

/// Moves frames between the websocket and the channels until either side closes.
async fn pump(mut stream: Stream, mut far: CmSocket) {
    let mut ping = interval(PING_INTERVAL);
    ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
    ping.reset();
    let mut silent_pings = 0;
    loop {
        tokio::select! {
            outgoing = far.incoming.recv() => {
                let Some(frame) = outgoing else { break };
                if stream.send(WsMessage::Binary(frame.into())).await.is_err() {
                    return;
                }
            }
            incoming = stream.next() => {
                silent_pings = 0;
                match incoming {
                    Some(Ok(WsMessage::Binary(frame))) => {
                        if far.outgoing.send(frame.into()).is_err() {
                            break;
                        }
                    }
                    Some(Ok(WsMessage::Close(_)) | Err(_)) | None => return,
                    Some(Ok(_)) => {}
                }
            }
            _ = ping.tick() => {
                silent_pings += 1;
                if silent_pings > MAX_SILENT_PINGS
                    || stream.send(WsMessage::Ping(Vec::new().into())).await.is_err()
                {
                    return;
                }
            }
        }
    }
    // Our side is done. The other side may already be gone, which is fine.
    let _ = stream.close(None).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    /// A websocket server that echoes binary frames until told to close.
    async fn echo_server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            let mut stream = tokio_tungstenite::accept_async(tcp).await.unwrap();
            stream
                .send(WsMessage::Text("ignored".into()))
                .await
                .unwrap();
            while let Some(Ok(message)) = stream.next().await {
                match message {
                    WsMessage::Binary(frame) if frame.as_ref() == b"close" => break,
                    WsMessage::Binary(frame) => {
                        stream.send(WsMessage::Binary(frame)).await.unwrap();
                    }
                    _ => {}
                }
            }
            let _ = stream.close(None).await;
        });
        format!("ws://{address}/cmsocket/")
    }

    #[tokio::test]
    async fn carries_binary_frames_both_ways_and_reports_a_close() {
        let connector = WebSocketConnector::new().unwrap();
        let url = echo_server().await;
        let mut socket = connector.open("local".to_owned(), &url).await.unwrap();
        assert_eq!(socket.endpoint, "local");
        for frame in [vec![1, 2, 3], vec![0; 70_000]] {
            socket.outgoing.send(frame.clone()).unwrap();
            assert_eq!(socket.incoming.recv().await, Some(frame));
        }
        socket.outgoing.send(b"close".to_vec()).unwrap();
        assert_eq!(socket.incoming.recv().await, None);
    }

    #[tokio::test]
    async fn a_refused_connection_is_an_error() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let connector = WebSocketConnector::new().unwrap();
        let result = connector
            .open("local".to_owned(), &format!("ws://{address}/"))
            .await;
        assert!(matches!(result, Err(ConnectError::Socket(_))));
    }
}
