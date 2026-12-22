//! Steam's directory of CMs.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;
use tokio::time::Instant;

use super::ConnectError;
use super::config::{
    CM_AVOID_TTL, CM_CHOICES, DIRECTORY_REALM, DIRECTORY_TIMEOUT, DIRECTORY_TTL, DIRECTORY_TYPE,
    DIRECTORY_URL, DIRECTORY_USER_AGENT,
};

#[derive(Deserialize)]
struct DirectoryResponse {
    response: DirectoryBody,
}

#[derive(Deserialize)]
struct DirectoryBody {
    #[serde(default)]
    serverlist: Vec<CmServer>,
}

#[derive(Debug, Clone, Deserialize)]
struct CmServer {
    endpoint: String,
    #[serde(rename = "type")]
    kind: String,
    realm: String,
    #[serde(rename = "wtd_load")]
    weighted_load: f64,
}

struct Listing {
    cell_id: u32,
    fetched: Instant,
    endpoints: Vec<String>,
}

#[derive(Default)]
struct State {
    listing: Option<Listing>,
    avoided: HashMap<String, Instant>,
}

/// Knows which CMs to try. The list is kept for a few minutes and shared by all accounts.
pub(super) struct Directory {
    http: reqwest::Client,
    state: Mutex<State>,
}

/// The CMs we can use, least loaded first.
fn parse_listing(body: &[u8]) -> Result<Vec<String>, ConnectError> {
    let parsed: DirectoryResponse =
        serde_json::from_slice(body).map_err(|error| ConnectError::Directory(error.to_string()))?;
    let mut servers = parsed.response.serverlist;
    servers.retain(|server| server.kind == DIRECTORY_TYPE && server.realm == DIRECTORY_REALM);
    servers.sort_by(|a, b| a.weighted_load.total_cmp(&b.weighted_load));
    if servers.is_empty() {
        return Err(ConnectError::NoServers);
    }
    Ok(servers.into_iter().map(|server| server.endpoint).collect())
}

impl State {
    fn listing(&self, cell_id: u32, now: Instant) -> Option<Vec<String>> {
        self.listing
            .as_ref()
            .filter(|kept| kept.cell_id == cell_id && now - kept.fetched < DIRECTORY_TTL)
            .map(|kept| kept.endpoints.clone())
    }

    /// The candidates to pick from. When every CM is being avoided, all get another chance.
    fn candidates(&mut self, endpoints: Vec<String>, now: Instant) -> Vec<String> {
        self.avoided.retain(|_, since| now - *since < CM_AVOID_TTL);
        let mut usable: Vec<String> = endpoints
            .iter()
            .filter(|endpoint| !self.avoided.contains_key(*endpoint))
            .cloned()
            .collect();
        if usable.is_empty() {
            self.avoided.clear();
            usable = endpoints;
        }
        usable.truncate(CM_CHOICES);
        usable
    }
}

impl Directory {
    pub(super) fn new(http: reqwest::Client) -> Self {
        Self {
            http,
            state: Mutex::default(),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn avoid(&self, endpoint: &str) {
        self.state()
            .avoided
            .insert(endpoint.to_owned(), Instant::now());
    }

    /// A CM to connect to; `random` picks among the best candidates.
    pub(super) async fn pick(&self, cell_id: u32, random: u32) -> Result<String, ConnectError> {
        let kept = self.state().listing(cell_id, Instant::now());
        let endpoints = match kept {
            Some(endpoints) => endpoints,
            None => self.fetch(cell_id).await?,
        };
        let candidates = self.state().candidates(endpoints, Instant::now());
        let index = random as usize % candidates.len().max(1);
        candidates
            .into_iter()
            .nth(index)
            .ok_or(ConnectError::NoServers)
    }

    async fn fetch(&self, cell_id: u32) -> Result<Vec<String>, ConnectError> {
        let request = self
            .http
            .get(format!("{DIRECTORY_URL}{cell_id}"))
            .header(reqwest::header::USER_AGENT, DIRECTORY_USER_AGENT)
            .timeout(DIRECTORY_TIMEOUT);
        let body = async { request.send().await?.error_for_status()?.bytes().await }
            .await
            .map_err(|error| ConnectError::Directory(error.to_string()))?;
        let endpoints = parse_listing(&body)?;
        self.state().listing = Some(Listing {
            cell_id,
            fetched: Instant::now(),
            endpoints: endpoints.clone(),
        });
        Ok(endpoints)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(endpoint: &str, kind: &str, realm: &str, load: f64) -> serde_json::Value {
        serde_json::json!({
            "endpoint": endpoint, "legacy_endpoint": endpoint, "type": kind, "dc": "fra2",
            "realm": realm, "load": 10, "wtd_load": load,
        })
    }

    #[test]
    fn keeps_global_websocket_servers_least_loaded_first() {
        let body = serde_json::json!({ "response": { "success": true, "serverlist": [
            server("busy:443", "websockets", "steamglobal", 90.5),
            server("tcp:27017", "netfilter", "steamglobal", 1.0),
            server("china:443", "websockets", "steamchina", 1.0),
            server("idle:443", "websockets", "steamglobal", 10.25),
        ]}});
        let endpoints = parse_listing(body.to_string().as_bytes()).unwrap();
        assert_eq!(endpoints, ["idle:443", "busy:443"]);
    }

    #[test]
    fn an_empty_or_broken_listing_is_an_error() {
        let empty = parse_listing(br#"{"response":{"serverlist":[]}}"#);
        assert!(matches!(empty, Err(ConnectError::NoServers)));
        assert!(matches!(
            parse_listing(b"<html>"),
            Err(ConnectError::Directory(_))
        ));
    }

    #[test]
    fn avoided_servers_come_back_when_nothing_else_is_left_or_time_is_up() {
        let now = Instant::now();
        let both = || vec!["a".to_owned(), "b".to_owned()];
        let mut state = State::default();
        state.avoided.insert("a".to_owned(), now);
        assert_eq!(state.candidates(both(), now), ["b"]);
        state.avoided.insert("b".to_owned(), now);
        assert_eq!(state.candidates(both(), now), ["a", "b"]);
        state.avoided.insert("a".to_owned(), now);
        assert_eq!(state.candidates(both(), now + CM_AVOID_TTL), ["a", "b"]);
    }

    #[test]
    fn only_the_best_few_are_candidates() {
        let endpoints = (0..9).map(|index| index.to_string()).collect();
        let picked = State::default().candidates(endpoints, Instant::now());
        assert_eq!(picked, ["0", "1", "2", "3", "4"]);
    }
}
