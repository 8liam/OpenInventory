use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use jiff::tz::TimeZone;
use oi_core::cases::types::{HistorySyncState, HistorySyncStatus};

use super::sync::CookieError;
use super::types::{HistoryCursor, HistoryProgress};
use super::{CookieSource, HistorySync};
use crate::http::{FetchError, FetchResponse};
use crate::test_support::{NOW, OTHER_STEAM_ID, STEAM_ID, TestDb, TestFetch};

const LAST_PAGE: &str = r#"{"success":true,"html":"","descriptions":{}}"#;

/// Hands out no cookies and notes whether each request asked for fresh ones.
#[derive(Default)]
struct Cookies(Mutex<Vec<bool>>);

impl CookieSource for Cookies {
    fn web_cookies<'a>(
        &'a self,
        _steam_id: &'a str,
        refresh: bool,
    ) -> BoxFuture<'a, Result<Vec<String>, CookieError>> {
        self.0.lock().unwrap().push(refresh);
        async { Ok(Vec::new()) }.boxed()
    }
}

struct Setup {
    test: TestDb,
    http: Arc<TestFetch>,
    cookies: Arc<Cookies>,
    sync: HistorySync,
}

impl Setup {
    /// `answer` gets the number of requests before this one.
    fn new(
        answer: impl Fn(usize) -> Result<FetchResponse, FetchError> + Send + Sync + 'static,
    ) -> Self {
        let test = TestDb::new();
        let asked = Mutex::new(0);
        let http = TestFetch::new(move |_| {
            let mut asked = asked.lock().unwrap();
            *asked += 1;
            answer(*asked - 1)
        });
        let cookies = Arc::new(Cookies::default());
        let sync = HistorySync::new(
            test.db.clone(),
            http.clone(),
            cookies.clone(),
            test.clock.clone(),
            TimeZone::UTC,
        );
        Self {
            test,
            http,
            cookies,
            sync,
        }
    }

    fn state(&self, steam_id: &str) -> HistorySyncState {
        self.sync.status(steam_id).unwrap().state
    }

    /// Runs a sync to its end. Time is paused, so its waits take none.
    async fn sync(&self, steam_id: &str) -> HistorySyncStatus {
        self.sync.start(steam_id, true).unwrap();
        while self.state(steam_id) == HistorySyncState::Running {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        self.sync.status(steam_id).unwrap()
    }
}

fn page_with_cursor(html: &str) -> FetchResponse {
    let page = serde_json::json!({
        "success": true,
        "html": html,
        "descriptions": [],
        "cursor": { "time": 1, "time_frac": 2, "s": "next" },
    });
    page.to_string().as_str().into()
}

const ROW: &str = r#"<div class="tradehistoryrow"><div class="tradehistory_date">1 Jan, 2025<div class="tradehistory_timestamp">9:00am</div></div><div class="tradehistory_event_description">Traded</div><div class="tradehistory_items"><div class="tradehistory_items_plusminus">+</div><a class="history_item" id="history1_2" data-appid="730" data-classid="1" data-instanceid="2"></a></div></div>"#;

#[tokio::test(start_paused = true)]
async fn a_started_sync_reads_nothing_until_it_is_let_go() {
    let setup = Setup::new(|_| Ok(LAST_PAGE.into()));
    let hold = setup.sync.start(STEAM_ID, true).unwrap();
    assert!(hold.is_some());
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert_eq!(setup.state(STEAM_ID), HistorySyncState::Running);
    assert!(setup.http.requests().is_empty());

    drop(hold);
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert_eq!(setup.state(STEAM_ID), HistorySyncState::Idle);
    assert_eq!(setup.http.requests().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn an_automatic_sync_reads_a_new_history_and_then_leaves_it_until_it_is_stale() {
    let setup = Setup::new(|_| Ok(LAST_PAGE.into()));
    setup.sync.start(STEAM_ID, true).unwrap();
    assert_eq!(setup.state(STEAM_ID), HistorySyncState::Running);
    let status = setup.sync(STEAM_ID).await;
    assert_eq!(status.state, HistorySyncState::Idle);
    assert!(status.complete);
    assert_eq!((status.pages, status.last_sync_at), (1, Some(NOW)));
    assert!(setup.http.requests()[0].url.contains("time%5D=1800000000&"));

    setup.test.clock.advance(Duration::from_secs(15 * 60 - 1));
    setup.sync(STEAM_ID).await;
    assert_eq!(setup.http.requests().len(), 1);
    setup.test.clock.advance(Duration::from_secs(1));
    setup.sync(STEAM_ID).await;
    assert_eq!(setup.http.requests().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn an_unfinished_first_pass_resumes_where_it_stopped() {
    let setup = Setup::new(|_| Ok(LAST_PAGE.into()));
    let interrupted = HistoryProgress {
        complete: false,
        resume_from: Some(HistoryCursor {
            time: 1,
            time_frac: 0,
            s: "cursor".to_owned(),
        }),
        updated_at: NOW,
    };
    let db = &setup.test.db;
    db.save_history_progress(STEAM_ID, &interrupted).unwrap();
    assert!(setup.sync(STEAM_ID).await.complete);
    assert!(setup.http.requests()[0].url.contains("time%5D=1&"));
    let progress = db.load_history_progress(STEAM_ID).unwrap().unwrap();
    assert_eq!(progress.resume_from, None);
}

#[tokio::test(start_paused = true)]
async fn a_finished_history_is_read_only_up_to_known_events() {
    let setup = Setup::new(|asked| {
        Ok(if asked == 1 {
            LAST_PAGE.into()
        } else {
            page_with_cursor(ROW)
        })
    });
    let first = setup.sync(STEAM_ID).await;
    assert_eq!((first.pages, first.events), (2, 1));
    setup.test.clock.advance(Duration::from_secs(3600));
    let second = setup.sync(STEAM_ID).await;
    assert_eq!((second.pages, second.events), (1, 0));
    assert!(second.complete);
}

#[tokio::test(start_paused = true)]
async fn a_turned_away_session_is_refreshed_once() {
    let refused = || Ok(r#"{"success":false}"#.into());
    let setup = Setup::new(move |asked| {
        if asked == 0 {
            refused()
        } else {
            Ok(LAST_PAGE.into())
        }
    });
    assert_eq!(setup.sync(STEAM_ID).await.message, None);
    assert_eq!(*setup.cookies.0.lock().unwrap(), [false, true]);

    let setup = Setup::new(move |_| refused());
    let message = setup.sync(STEAM_ID).await.message;
    assert_eq!(message.as_deref(), Some("Steam did not return history"));
    assert_eq!(setup.http.requests().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn rate_limits_are_waited_out_eight_times() {
    let limited = || {
        Ok(FetchResponse {
            status: 429,
            ..FetchResponse::from("")
        })
    };
    let setup = Setup::new(move |asked| {
        if asked < 8 {
            limited()
        } else {
            Ok(LAST_PAGE.into())
        }
    });
    let started = tokio::time::Instant::now();
    assert_eq!(setup.sync(STEAM_ID).await.message, None);
    assert!(started.elapsed() >= Duration::from_secs(8 * 15));

    let setup = Setup::new(move |_| limited());
    let message = setup.sync(STEAM_ID).await.message;
    assert_eq!(message.as_deref(), Some("Steam is rate limiting"));
    assert_eq!(setup.http.requests().len(), 9);
}

#[tokio::test(start_paused = true)]
async fn one_accounts_failure_never_shows_on_another() {
    let setup = Setup::new(|_| Err(FetchError::Failed("steam is down".to_owned())));
    let broken = setup.sync(STEAM_ID).await;
    assert_eq!(broken.state, HistorySyncState::Error);
    assert_eq!(broken.message.as_deref(), Some("fetch failed"));
    let other = setup.sync.status(OTHER_STEAM_ID).unwrap();
    assert_eq!((other.state, other.message), (HistorySyncState::Idle, None));
}
