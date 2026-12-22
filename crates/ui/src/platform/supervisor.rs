//! Starts the server again when it dies, as `electron/server-supervisor.ts` does.

use std::fmt::Display;
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep};

#[derive(Clone, Copy, Debug)]
pub struct RestartPolicy {
    pub max_attempts: u32,
    pub delay: Duration,
    /// A server that stayed up this long gets a fresh set of attempts.
    pub stable_uptime: Duration,
}

pub const SERVER_RESTART: RestartPolicy = RestartPolicy {
    max_attempts: 3,
    delay: Duration::from_millis(500),
    stable_uptime: Duration::from_secs(60),
};

/// Why nothing is served any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    Stopped,
    GaveUp,
}

/// Resolves once `stop` turns true, or the app that would turn it is gone.
pub async fn stopped(stop: &mut watch::Receiver<bool>) {
    // An error means the sender was dropped.
    let _ = stop.wait_for(|stop| *stop).await;
}

/// Keeps a server alive that is already serving as `task`. When it ends without being asked to,
/// `launch` starts another, a bounded number of times before giving up. `stop` ends it for good.
pub async fn keep_alive<L, F, E>(
    mut task: JoinHandle<()>,
    launch: L,
    policy: RestartPolicy,
    mut stop: watch::Receiver<bool>,
) -> Ended
where
    L: Fn() -> F,
    F: Future<Output = Result<JoinHandle<()>, E>>,
    E: Display,
{
    let mut attempts = 0;
    loop {
        let serving_since = Instant::now();
        let ended = task.await;
        if *stop.borrow() {
            return Ended::Stopped;
        }
        tracing::warn!(?ended, "[server] stopped unexpectedly");
        if serving_since.elapsed() >= policy.stable_uptime {
            attempts = 0;
        }
        task = loop {
            if attempts >= policy.max_attempts {
                return Ended::GaveUp;
            }
            attempts += 1;
            let relaunch = async {
                sleep(policy.delay).await;
                launch().await
            };
            let relaunched = tokio::select! {
                biased;
                () = stopped(&mut stop) => return Ended::Stopped,
                relaunched = relaunch => relaunched,
            };
            match relaunched {
                Ok(task) => break task,
                Err(error) => tracing::warn!(%error, "[server] restart failed"),
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};

    use tokio::sync::oneshot;

    use super::*;

    const POLICY: RestartPolicy = RestartPolicy {
        max_attempts: 3,
        delay: Duration::from_millis(1),
        stable_uptime: Duration::from_secs(60),
    };

    /// Servers that run until they are crashed or stopped.
    struct Fake {
        launches: Arc<AtomicU32>,
        fail_starts: Arc<AtomicBool>,
        crash: Arc<Mutex<Option<oneshot::Sender<()>>>>,
        stop: watch::Sender<bool>,
        supervised: JoinHandle<Ended>,
    }

    impl Fake {
        async fn start(policy: RestartPolicy) -> Self {
            let launches = Arc::new(AtomicU32::new(0));
            let fail_starts = Arc::new(AtomicBool::new(false));
            let crash = Arc::new(Mutex::new(None));
            let (stop, stopping) = watch::channel(false);
            let launch = {
                let (launches, fail_starts) = (Arc::clone(&launches), Arc::clone(&fail_starts));
                let (crash, stopping) = (Arc::clone(&crash), stopping.clone());
                move || {
                    launches.fetch_add(1, Ordering::SeqCst);
                    let (sender, crashed) = oneshot::channel();
                    let refused = fail_starts.load(Ordering::SeqCst);
                    if !refused {
                        *crash.lock().unwrap() = Some(sender);
                    }
                    let mut stopping = stopping.clone();
                    async move {
                        if refused {
                            return Err("no start");
                        }
                        Ok(tokio::spawn(async move {
                            tokio::select! {
                                _ = crashed => panic!("crashed"),
                                () = stopped(&mut stopping) => {}
                            }
                        }))
                    }
                }
            };
            let first = launch().await.unwrap();
            let supervised = tokio::spawn(keep_alive(first, launch, policy, stopping));
            Self {
                launches,
                fail_starts,
                crash,
                stop,
                supervised,
            }
        }

        async fn crash(&self) {
            let crash = self.crash.lock().unwrap().take();
            crash.unwrap().send(()).unwrap();
            settle().await;
        }

        fn launches(&self) -> u32 {
            self.launches.load(Ordering::SeqCst)
        }

        async fn stop(self) -> Ended {
            self.stop.send_replace(true);
            self.supervised.await.unwrap()
        }
    }

    /// The clock is paused, so this only lets everything due before it run.
    async fn settle() {
        sleep(Duration::from_millis(20)).await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_server_that_dies_after_startup_is_started_again() {
        let server = Fake::start(POLICY).await;
        server.crash().await;
        assert_eq!(server.launches(), 2);
        assert_eq!(server.stop().await, Ended::Stopped);
    }

    #[tokio::test(start_paused = true)]
    async fn restarts_are_bounded() {
        let server = Fake::start(POLICY).await;
        server.fail_starts.store(true, Ordering::SeqCst);
        server.crash().await;
        assert_eq!(server.launches(), 1 + 3);
        assert_eq!(server.supervised.await.unwrap(), Ended::GaveUp);
    }

    #[tokio::test(start_paused = true)]
    async fn a_server_that_keeps_crashing_right_after_serving_also_runs_out() {
        let server = Fake::start(POLICY).await;
        for _ in 0..=3 {
            server.crash().await;
        }
        assert_eq!(server.launches(), 1 + 3);
        assert_eq!(server.supervised.await.unwrap(), Ended::GaveUp);
    }

    #[tokio::test(start_paused = true)]
    async fn a_long_enough_run_earns_a_fresh_set_of_attempts() {
        let server = Fake::start(POLICY).await;
        for _ in 0..=3 {
            sleep(POLICY.stable_uptime).await;
            server.crash().await;
        }
        assert_eq!(server.launches(), 1 + 4);
        assert_eq!(server.stop().await, Ended::Stopped);
    }

    #[tokio::test(start_paused = true)]
    async fn stopping_never_restarts() {
        let server = Fake::start(POLICY).await;
        let launches = Arc::clone(&server.launches);
        assert_eq!(server.stop().await, Ended::Stopped);
        settle().await;
        assert_eq!(launches.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn stopping_cancels_a_pending_restart() {
        let policy = RestartPolicy {
            delay: Duration::from_secs(10),
            ..POLICY
        };
        let server = Fake::start(policy).await;
        let launches = Arc::clone(&server.launches);
        server.crash().await;
        assert_eq!(server.stop().await, Ended::Stopped);
        sleep(Duration::from_secs(20)).await;
        assert_eq!(launches.load(Ordering::SeqCst), 1);
    }
}
