//! One connection to Steam and the tasks waiting for it.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use oi_core::storage::config::CS2_RUNNING_MESSAGE;
use oi_core::storage::config::storage_limits::{GC_IDLE_RELEASE, RECONNECT_BASE, RECONNECT_MAX};
use oi_core::storage::gc_config::{casket_notification, item_def};
use oi_core::storage::types::AuthState;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, sleep_until};

use super::super::config::message;
use super::context::{Context, Live};
use super::events::TaskEvents;
use super::task::{self, Task, TaskResult};
use super::units::storage_units;
use crate::gateway::UserFacingError;
use crate::net::BoxFuture;
use crate::{GcEvent, GcItem, SteamEvent};

/// Doubles from the base with every attempt so far, up to the maximum.
pub(super) fn backoff(attempts: u32) -> Duration {
    RECONNECT_BASE
        .saturating_mul(2_u32.saturating_pow(attempts))
        .min(RECONNECT_MAX)
}

/// A task and everyone who wants its result.
struct Entry {
    task: Arc<Task>,
    replies: Vec<oneshot::Sender<TaskResult>>,
    /// The sync that follows a logon. It is retried until it succeeds.
    initial: bool,
}

impl Entry {
    fn answer(self, result: &TaskResult) {
        for reply in self.replies {
            // Whoever asked may have gone away.
            let _ = reply.send(result.clone());
        }
    }
}

struct Running {
    entry: Entry,
    work: BoxFuture<'static, TaskResult>,
    /// Dropping it ends the work.
    events: mpsc::UnboundedSender<SteamEvent>,
}

/// What a connection wants from its actor next.
pub(super) enum Step {
    Event(SteamEvent),
    /// The running task is done.
    Finished(TaskResult),
    /// Time to try the first sync again.
    SyncDue,
    /// The session has been idle for long enough.
    ReleaseDue,
}

pub(super) struct Connection {
    live: Arc<Live>,
    events: mpsc::UnboundedReceiver<SteamEvent>,
    /// Steam has accepted the login at least once.
    logged_on: bool,
    /// Steam reports another device is playing, so we can't open a session.
    playing_blocked: bool,
    /// The initial sync is waiting or running.
    sync_pending: bool,
    sync_attempts: u32,
    sync_at: Option<Instant>,
    release_at: Option<Instant>,
    waiting: VecDeque<Entry>,
    running: Option<Running>,
}

async fn at(time: Option<Instant>) {
    match time {
        Some(time) => sleep_until(time).await,
        None => std::future::pending().await,
    }
}

impl Connection {
    pub(super) fn new(live: Arc<Live>, events: mpsc::UnboundedReceiver<SteamEvent>) -> Self {
        Self {
            live,
            events,
            logged_on: false,
            playing_blocked: false,
            sync_pending: false,
            sync_attempts: 0,
            sync_at: None,
            release_at: None,
            waiting: VecDeque::new(),
            running: None,
        }
    }

    pub(super) fn live(&self) -> &Arc<Live> {
        &self.live
    }

    pub(super) fn is_logged_on(&self) -> bool {
        self.logged_on
    }

    /// Safe to drop and call again. Events come before the running task, so the snapshot always
    /// reflects what Steam said before the task reacts to it.
    pub(super) async fn next(&mut self, context: &Arc<Context>) -> Step {
        if self.running.is_none() {
            self.start_waiting(context);
        }
        let work = async {
            match &mut self.running {
                Some(running) => running.work.as_mut().await,
                None => std::future::pending().await,
            }
        };
        let event = async {
            match self.events.recv().await {
                Some(event) => event,
                // `Ended` came before this and got the connection closed.
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            biased;
            event = event => Step::Event(event),
            result = work => Step::Finished(result),
            () = at(self.sync_at) => Step::SyncDue,
            () = at(self.release_at) => Step::ReleaseDue,
        }
    }

    fn start_waiting(&mut self, context: &Arc<Context>) {
        let Some(entry) = self.waiting.pop_front() else {
            return;
        };
        self.release_at = None;
        let (events, receiver) = mpsc::unbounded_channel();
        let work = task::run(
            Arc::clone(context),
            Arc::clone(&self.live),
            TaskEvents::new(receiver),
            Arc::clone(&entry.task),
        );
        self.running = Some(Running {
            entry,
            work: Box::pin(work),
            events,
        });
    }

    /// Runs `task` after the ones before it, or shares the result of one that does the same.
    pub(super) fn submit(&mut self, task: Task, reply: Option<oneshot::Sender<TaskResult>>) {
        let running = self.running.as_mut().map(|running| &mut running.entry);
        let same = running
            .filter(|entry| entry.task.answers(&task, true))
            .or_else(|| {
                let mut waiting = self.waiting.iter_mut();
                waiting.find(|entry| entry.task.answers(&task, false))
            });
        match same {
            Some(entry) => entry.replies.extend(reply),
            None => self.waiting.push_back(Entry {
                task: Arc::new(task),
                replies: reply.into_iter().collect(),
                initial: false,
            }),
        }
    }

    /// Reads the inventory for the first time on this connection.
    pub(super) fn start_initial_sync(&mut self) {
        self.sync_at = None;
        if self.live.is_synced() || self.sync_pending {
            return;
        }
        self.sync_pending = true;
        self.waiting.push_back(Entry {
            task: Arc::new(Task::Sync { force: false }),
            replies: Vec::new(),
            initial: true,
        });
    }

    pub(super) fn finish(&mut self, context: &Context, result: TaskResult) {
        let idle_until = Instant::now() + GC_IDLE_RELEASE;
        self.release_at = self.live.is_playing().then_some(idle_until);
        let Some(Running { entry, .. }) = self.running.take() else {
            return;
        };
        if entry.initial {
            self.sync_pending = false;
            match &result {
                Ok(_) => self.sync_attempts = 0,
                Err(error) => self.retry_sync(context, error),
            }
        }
        entry.answer(&result);
    }

    /// Retries with backoff, or straight away when Steam says the other device stopped playing.
    fn retry_sync(&mut self, context: &Context, error: &UserFacingError) {
        context.snapshot.set_auth(AuthState::Connecting {
            detail: error.message.clone(),
        });
        if self.playing_blocked {
            return;
        }
        self.sync_at = Some(Instant::now() + backoff(self.sync_attempts));
        self.sync_attempts += 1;
    }

    pub(super) fn release_gc(&mut self) {
        self.release_at = None;
        self.live.release();
    }

    /// Acts on an event, then passes it to the running task.
    pub(super) fn handle(&mut self, context: &Context, event: SteamEvent) {
        match &event {
            SteamEvent::LoggedOn => self.on_logged_on(context),
            SteamEvent::PlayingState { blocked, .. } => self.on_playing_state(context, *blocked),
            SteamEvent::Gc(
                GcEvent::ItemAcquired(item)
                | GcEvent::ItemRemoved(item)
                | GcEvent::ItemChanged { new: item, .. },
            ) => self.on_item(context, item),
            SteamEvent::Gc(GcEvent::Connected) => self.live.settle_offers(),
            SteamEvent::Gc(GcEvent::Customization { kind, item_ids })
                if *kind == casket_notification::CONTENTS =>
            {
                if let Some(terminal) = item_ids.first() {
                    self.live.settle_offer(*terminal);
                }
            }
            _ => {}
        }
        if let Some(running) = &self.running {
            // The task may have just finished.
            let _ = running.events.send(event);
        }
    }

    /// Steam sends this again after every automatic relogin; only the first one starts a sync.
    fn on_logged_on(&mut self, context: &Context) {
        if std::mem::replace(&mut self.logged_on, true) {
            return;
        }
        context.snapshot.set_auth(AuthState::Connecting {
            detail: message::CONNECTING_TO_CS2.to_owned(),
        });
        self.start_initial_sync();
    }

    fn on_playing_state(&mut self, context: &Context, blocked: bool) {
        let was_blocked = std::mem::replace(&mut self.playing_blocked, blocked);
        if blocked {
            context
                .snapshot
                .set_sync_error(Some(CS2_RUNNING_MESSAGE.to_owned()));
            // Another device holds the session, so drop our own claim to start clean next time.
            if !was_blocked && self.live.is_playing() {
                self.release_gc();
            }
            if !self.live.is_synced() {
                context.snapshot.set_auth(AuthState::Connecting {
                    detail: CS2_RUNNING_MESSAGE.to_owned(),
                });
            }
        } else if was_blocked {
            context.snapshot.set_sync_error(None);
            self.start_initial_sync();
        }
    }

    /// Items that change during a session (our own moves, mostly) only need the UI nudged.
    fn on_item(&self, context: &Context, item: &GcItem) {
        if item.def_index == item_def::STORAGE_UNIT {
            let units = storage_units(&self.live.client.inventory());
            context.snapshot.set_units(units);
        } else {
            context.snapshot.touch();
        }
    }

    /// Logs off and settles every task. When it returns, nothing of this connection touches the
    /// snapshot or the store any more.
    pub(super) async fn close(self, context: &Context) {
        context.set_live(None);
        let client = self.live.client.clone();
        // Steam may take seconds to confirm, and nobody has to wait for that.
        tokio::spawn(async move { client.log_off().await });
        if let Some(Running {
            entry,
            work,
            events,
        }) = self.running
        {
            drop(events);
            let result = work.await;
            entry.answer(&result);
        }
        for entry in self.waiting {
            let error = UserFacingError::not_connected();
            entry.task.refuse(context, &error);
            entry.answer(&Err(error));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_doubles_up_to_five_minutes() {
        let seconds: Vec<_> = [0, 1, 2, 7, 8, 40]
            .map(|attempts| backoff(attempts).as_secs())
            .into();
        assert_eq!(seconds, [2, 4, 8, 256, 300, 300]);
    }
}
