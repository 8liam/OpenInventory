//! Accepting connections, and letting go of them when the server stops.

use std::io;

use axum::Router;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

use super::config::ACCEPT_RETRY;
use crate::config::server_limits::{HEADERS_TIMEOUT, SHUTDOWN_GRACE};

/// Serves until `shutdown` resolves. Then it ends the event streams through `closing`, lets the
/// responses under way finish, and cuts what is left after the grace period.
pub(super) async fn serve(
    listener: TcpListener,
    router: Router,
    closing: &watch::Sender<bool>,
    shutdown: impl Future<Output = ()>,
) {
    let mut connections = JoinSet::new();
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            () = &mut shutdown => break,
            stream = accept(&listener) => {
                connections.spawn(answer(stream, router.clone(), closing.subscribe()));
            }
            // Finished ones are let go of as they end, not kept until the server stops.
            Some(_) = connections.join_next() => {}
        }
    }
    drop(listener);
    closing.send_replace(true);
    let drained = async { while connections.join_next().await.is_some() {} };
    if timeout(SHUTDOWN_GRACE, drained).await.is_err() {
        tracing::warn!(open = connections.len(), "cutting connections still open");
        connections.shutdown().await;
    }
}

/// Resolves once the server is stopping.
pub(super) async fn closed(closing: &mut watch::Receiver<bool>) {
    // An error means the server itself is gone, which is the same news.
    let _ = closing.wait_for(|closing| *closing).await;
}

async fn accept(listener: &TcpListener) -> TcpStream {
    loop {
        let error = match listener.accept().await {
            Ok((stream, _)) => return stream,
            Err(error) => error,
        };
        // The client gave up before it was accepted; that says nothing about the next one.
        let is_clients = matches!(
            error.kind(),
            io::ErrorKind::ConnectionAborted
                | io::ErrorKind::ConnectionRefused
                | io::ErrorKind::ConnectionReset
        );
        if !is_clients {
            tracing::error!(%error, "could not accept a connection");
            sleep(ACCEPT_RETRY).await;
        }
    }
}

async fn answer(stream: TcpStream, router: Router, mut closing: watch::Receiver<bool>) {
    if let Err(error) = stream.set_nodelay(true) {
        tracing::debug!(%error, "could not turn off send delays");
    }
    let connection = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADERS_TIMEOUT)
        .serve_connection(TokioIo::new(stream), TowerToHyperService::new(router));
    tokio::pin!(connection);
    let ended = tokio::select! {
        ended = connection.as_mut() => ended,
        () = closed(&mut closing) => {
            connection.as_mut().graceful_shutdown();
            connection.await
        }
    };
    // Browsers drop connections all the time.
    if let Err(error) = ended {
        tracing::debug!(%error, "a connection ended early");
    }
}
