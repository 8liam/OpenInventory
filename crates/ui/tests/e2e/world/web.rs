//! The web as the server sees it: the fixture's price feeds and item files, which a test can take
//! down, and pages a test writes itself.

use super::tap::PATIENCE;
use futures::future::BoxFuture;
use oi_server::http::{Fetch, FetchError, FetchRequest, FetchResponse};
use std::sync::{Arc, Condvar, Mutex};

pub struct Web {
    files: Arc<dyn Fetch>,
    /// Each address asked for, with the cookies sent along.
    asked: Mutex<Vec<(String, String)>>,
    noted: Condvar,
    /// What addresses that start like this answer with, instead of the fixture.
    pages: Mutex<Vec<(&'static str, &'static str)>>,
    /// Addresses that start like one of these do not answer.
    down: Mutex<Vec<&'static str>>,
}

impl Web {
    pub fn new(files: Arc<dyn Fetch>) -> Self {
        Self {
            files,
            asked: Mutex::default(),
            noted: Condvar::new(),
            pages: Mutex::default(),
            down: Mutex::default(),
        }
    }

    /// Every address asked for so far that starts with `start`.
    pub fn asked(&self, start: &str) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        let wanted = asked.iter().filter(|(url, _)| url.starts_with(start));
        wanted.map(|(url, _)| url.clone()).collect()
    }

    /// The cookies sent with each request to an address that starts with `start`.
    pub fn cookies_sent(&self, start: &str) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        let wanted = asked.iter().filter(|(url, _)| url.starts_with(start));
        wanted.map(|(_, cookies)| cookies.clone()).collect()
    }

    /// Waits until `times` requests went to addresses that start with `start`.
    #[track_caller]
    pub fn until_asked_times(&self, start: &str, times: usize) {
        let count = |asked: &Vec<(String, String)>| {
            let wanted = asked.iter().filter(|(url, _)| url.starts_with(start));
            wanted.count()
        };
        let asked = self.asked.lock().unwrap();
        let (asked, waited) = self
            .noted
            .wait_timeout_while(asked, PATIENCE, |asked| count(asked) < times)
            .unwrap();
        assert!(
            !waited.timed_out(),
            "{start} was asked for {} times, not {times}",
            count(&asked)
        );
    }

    /// Addresses that start with `start` answer with `body` from now on.
    pub fn serve(&self, start: &'static str, body: &'static str) {
        self.pages.lock().unwrap().push((start, body));
    }

    pub fn take_down(&self, start: &'static str) {
        self.down.lock().unwrap().push(start);
    }

    pub fn bring_back(&self) {
        self.down.lock().unwrap().clear();
    }
}

impl Fetch for Web {
    fn fetch(&self, request: FetchRequest) -> BoxFuture<'_, Result<FetchResponse, FetchError>> {
        let cookies = request.headers.iter().find(|(name, _)| *name == "cookie");
        let cookies = cookies.map(|(_, value)| value.clone()).unwrap_or_default();
        self.asked
            .lock()
            .unwrap()
            .push((request.url.clone(), cookies));
        self.noted.notify_all();
        let is_down = {
            let down = self.down.lock().unwrap();
            down.iter().any(|start| request.url.starts_with(start))
        };
        if is_down {
            let refused = FetchError::Failed("connection refused".to_owned());
            return Box::pin(std::future::ready(Err(refused)));
        }
        let page = {
            let pages = self.pages.lock().unwrap();
            let page = pages
                .iter()
                .find(|(start, _)| request.url.starts_with(start));
            page.map(|(_, body)| *body)
        };
        if let Some(body) = page {
            let answer = FetchResponse {
                status: 200,
                url: request.url,
                body: body.into(),
            };
            return Box::pin(std::future::ready(Ok(answer)));
        }
        self.files.fetch(request)
    }
}
