//! The HTTP API and the web app's files.
//!
//! Every request goes through [`router::router`]: the host and password checks, then the endpoint
//! its path names. `GET` endpoints are in `reads`, `POST` ones in `writes`.

mod app;
mod body;
mod config;
mod connections;
mod events;
mod failure;
mod guard;
mod images;
mod page_policy;
mod query;
mod reads;
mod recorder;
mod respond;
mod router;
mod scopes;
mod static_files;
mod terminals;
mod trade_ups;
mod writes;

use std::sync::Arc;

use tokio::net::TcpListener;

use crate::config::ServerSettings;
use crate::upstreams::Upstreams;
use app::App;
use recorder::Recorder;

pub use app::StartError;

/// The whole server, ready to answer.
pub struct Server {
    app: Arc<App>,
    recorder: Recorder,
}

impl Server {
    /// Opens the data directory, loads the item catalog and connects the first account.
    ///
    /// `settings.host` and `settings.port` are for whoever makes the listener; nothing here reads
    /// them.
    pub async fn open(settings: ServerSettings, upstreams: Upstreams) -> Result<Self, StartError> {
        let app = Arc::new(App::open(settings, upstreams).await?);
        let recorder = Recorder::start(&app);
        // Only the first account connects at start (what a single-account install always did, so
        // headless history keeps recording); the rest connect when first used.
        if let Some(first) = app.accounts.ids().first() {
            let connecting = app.accounts.get(first);
            connecting.map_err(|error| StartError::FirstAccount(error.message))?;
        }
        Ok(Self { app, recorder })
    }

    /// Answers requests on `listener` until `shutdown` resolves, then lets the ones under way
    /// finish, for a few seconds at most. Accounts are disconnected and the database is closed
    /// once this returns and nothing uses them any more.
    pub async fn serve(self, listener: TcpListener, shutdown: impl Future<Output = ()>) {
        let router = router::router(Arc::clone(&self.app));
        connections::serve(listener, router, &self.app.closing, async {
            shutdown.await;
            drop(self.recorder);
        })
        .await;
    }
}
