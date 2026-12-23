//! How a task waits for Steam: every wait ends when the connection or the GC session does.

use std::time::Duration;

use oi_core::storage::config::CS2_RUNNING_MESSAGE;
use tokio::sync::mpsc;
use tokio::time::timeout;

use super::super::config::message;
use crate::{GcEvent, SteamError, SteamEvent};

/// The GC session the task had is over. Another one may open while the task still runs, but not for
/// it: nobody knows what became of its last message. The text says why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Lost(pub &'static str);

/// Why a message got no answer. After the last two nobody knows whether the GC acted on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Unanswered {
    /// The text says why.
    NotSent(&'static str),
    TimedOut,
    Lost,
}

/// The events of one task, from the moment it started. The actor hands them over after it has
/// acted on them itself, and closes the channel to stop the task.
pub(super) struct TaskEvents {
    receiver: mpsc::UnboundedReceiver<SteamEvent>,
    lost: Option<Lost>,
}

impl TaskEvents {
    pub(super) fn new(receiver: mpsc::UnboundedReceiver<SteamEvent>) -> Self {
        Self {
            receiver,
            lost: None,
        }
    }

    /// Whether the connection is being torn down.
    pub(super) fn is_closed(&self) -> bool {
        self.receiver.is_closed()
    }

    pub(super) fn lost(&mut self) -> Option<Lost> {
        self.catch_up();
        self.lost
    }

    /// Reads what has come in already.
    fn catch_up(&mut self) {
        while let Ok(event) = self.receiver.try_recv() {
            self.read(event);
        }
    }

    /// Every event, before anything has been lost.
    pub(super) async fn next_raw(&mut self) -> Option<SteamEvent> {
        self.receiver.recv().await
    }

    /// Notes what a lost session looks like, and passes on what the GC said.
    fn read(&mut self, event: SteamEvent) -> Option<GcEvent> {
        match event {
            // The client asks for a new session by itself. When Steam itself is gone, that is said
            // in the next event.
            SteamEvent::Gc(GcEvent::Disconnected(_)) => {
                self.lost.get_or_insert(Lost(message::NO_GC));
            }
            SteamEvent::Gc(event) => return Some(event),
            SteamEvent::Disconnected { .. } | SteamEvent::Ended(_) => {
                self.lost = Some(Lost(message::DISCONNECTED));
            }
            // The actor has just given up our own session.
            SteamEvent::PlayingState { blocked: true, .. } => {
                self.lost = Some(Lost(CS2_RUNNING_MESSAGE));
            }
            SteamEvent::PlayingState { .. } | SteamEvent::LoggedOn | SteamEvent::PersonaName(_) => {
            }
        }
        None
    }

    async fn next(&mut self) -> Result<GcEvent, Lost> {
        loop {
            if let Some(lost) = self.lost {
                return Err(lost);
            }
            match self.receiver.recv().await {
                Some(event) => {
                    if let Some(event) = self.read(event) {
                        return Ok(event);
                    }
                }
                None => self.lost = Some(Lost(message::DISCONNECTED)),
            }
        }
    }

    /// Resolves only when the session is lost.
    pub(super) async fn until_lost(&mut self) -> Lost {
        loop {
            if let Err(lost) = self.next().await {
                return lost;
            }
        }
    }

    pub(super) async fn pause(&mut self, duration: Duration) -> Result<(), Lost> {
        match timeout(duration, self.until_lost()).await {
            Ok(lost) => Err(lost),
            Err(_) => Ok(()),
        }
    }

    /// Sends one message and waits for the event that answers it. This is the only way tasks
    /// talk to the GC, and it never sends anything twice: the caller may be moving an item or
    /// opening a Terminal, and an answer that did not come says nothing about what happened.
    pub(super) async fn ask<T>(
        &mut self,
        limit: Duration,
        send: impl FnOnce() -> Result<(), SteamError>,
        answer: impl Fn(&GcEvent) -> Option<T>,
    ) -> Result<T, Unanswered> {
        // Only what comes after the message can be its answer.
        self.catch_up();
        if self.lost == Some(Lost(message::NO_GC)) {
            return Err(Unanswered::NotSent(message::NO_GC));
        }
        if self.lost.is_some() || self.is_closed() || send().is_err() {
            return Err(Unanswered::NotSent(message::NOT_CONNECTED));
        }
        let answered = async {
            loop {
                let event = self.next().await.map_err(|_| Unanswered::Lost)?;
                if let Some(answer) = answer(&event) {
                    return Ok(answer);
                }
            }
        };
        timeout(limit, answered)
            .await
            .unwrap_or(Err(Unanswered::TimedOut))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn only_what_comes_after_the_message_answers_it() {
        let (sender, receiver) = mpsc::unbounded_channel();
        let notice = || {
            SteamEvent::Gc(GcEvent::Customization {
                kind: 1013,
                item_ids: vec![],
            })
        };
        let answers =
            |event: &GcEvent| matches!(event, GcEvent::Customization { .. }).then_some(());
        let mut events = TaskEvents::new(receiver);
        let limit = Duration::from_secs(15);

        sender.send(notice()).unwrap();
        let answer = events.ask(limit, || Ok(()), answers).await;
        assert_eq!(answer, Err(Unanswered::TimedOut));

        let send = || {
            sender.send(notice()).unwrap();
            Ok(())
        };
        assert_eq!(events.ask(limit, send, answers).await, Ok(()));
    }
}
