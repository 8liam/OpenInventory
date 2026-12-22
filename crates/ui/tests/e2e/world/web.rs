//! The web as the server sees it: the fixture's price feeds and item files, which a test can take
//! down.

use futures::future::BoxFuture;
use oi_server::http::{Fetch, FetchError, FetchRequest, FetchResponse};
use std::sync::{Arc, Mutex};

pub struct Web {
    files: Arc<dyn Fetch>,
    asked: Mutex<Vec<String>>,
    /// Addresses that start like one of these do not answer.
    down: Mutex<Vec<&'static str>>,
}

impl Web {
    pub fn new(files: Arc<dyn Fetch>) -> Self {
        Self {
            files,
            asked: Mutex::default(),
            down: Mutex::default(),
        }
    }

    /// Every address asked for so far that starts with `start`.
    pub fn asked(&self, start: &str) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        let wanted = asked.iter().filter(|url| url.starts_with(start));
        wanted.cloned().collect()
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
        self.asked.lock().unwrap().push(request.url.clone());
        let is_down = {
            let down = self.down.lock().unwrap();
            down.iter().any(|start| request.url.starts_with(start))
        };
        if is_down {
            let refused = FetchError::Failed("connection refused".to_owned());
            return Box::pin(std::future::ready(Err(refused)));
        }
        self.files.fetch(request)
    }
}
