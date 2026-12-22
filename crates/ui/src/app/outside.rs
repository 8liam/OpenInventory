//! What other threads and programs want of the running app.

use super::config::message;
use super::launch::{fail, quit};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::App;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outside {
    /// Somebody started the app, or the Electron one, a second time.
    StartedAgain,
    /// The system asks the app to end: at logout, at shutdown, or from a terminal.
    AskedToQuit,
    /// The server died, and starting it again did not help.
    ServerGaveUp,
}

pub fn react(event: Outside, cx: &mut App) {
    match event {
        Outside::StartedAgain => {
            tracing::info!("[desktop] started a second time");
            cx.activate(true);
            for window in cx.windows() {
                if window
                    .update(cx, |_, window, _| window.activate_window())
                    .is_err()
                {
                    tracing::debug!("the window is gone already");
                }
            }
        }
        Outside::AskedToQuit => quit(cx),
        Outside::ServerGaveUp => fail(message::SERVER_STOPPED.to_owned(), cx),
    }
}

/// Where other threads put what happens.
pub fn listen(cx: &mut App) -> UnboundedSender<Outside> {
    let (sender, mut events) = unbounded();
    cx.spawn(async move |cx| {
        while let Some(event) = events.next().await {
            cx.update(|cx| react(event, cx));
        }
    })
    .detach();
    #[cfg(unix)]
    if let Err(error) = quit_on_signals(sender.clone()) {
        tracing::warn!(%error, "[desktop] cannot wait for signals");
    }
    sender
}

/// Otherwise the system would end the process at once, with the server in the middle of something.
#[cfg(unix)]
fn quit_on_signals(outside: UnboundedSender<Outside>) -> std::io::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()?;
    let (mut interrupt, mut terminate) = {
        let _entered = runtime.enter();
        (
            signal(SignalKind::interrupt())?,
            signal(SignalKind::terminate())?,
        )
    };
    std::thread::spawn(move || {
        runtime.block_on(async {
            tokio::select! {
                _ = interrupt.recv() => {}
                _ = terminate.recv() => {}
            }
        });
        // Fails only when the app has ended already.
        let _ = outside.unbounded_send(Outside::AskedToQuit);
    });
    Ok(())
}
