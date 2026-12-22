//! What the page tests share: the server of `tools/goldens/page.tsx`, with the same samples.

use crate::support::fixtures::{STEAM_ID_A, account_state, app_snapshot};
use crate::support::{FakeApi, Gate, Golden, Mounted, Reply, mount_at};
use leptos::prelude::*;
use leptos::tachys::view::{Mountable, Render};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

const SAMPLES: &str = include_str!("../../tools/goldens/pages.samples.json");
/// A reply that never comes.
pub const NEVER: &str = "never";
/// A server that fails with "boom".
pub const BROKEN: &str = "broken";

/// The response called `name` in `pages.samples.json`.
pub fn sample(name: &str) -> Value {
    let mut samples: Value = serde_json::from_str(SAMPLES).unwrap();
    let sample = samples[name].take();
    assert!(!sample.is_null(), "no sample {name:?}");
    sample
}

pub fn parsed<T: DeserializeOwned>(name: &str) -> T {
    serde_json::from_value(sample(name)).unwrap()
}

/// A server that answers with samples. List a path before the longer ones that start with it.
pub fn server(replies: &[(&str, &str)]) -> FakeApi {
    let api = FakeApi::install();
    for (prefix, name) in replies {
        let reply = match *name {
            NEVER => Reply::json(json!({})).after(&Gate::new()),
            BROKEN => Reply::status(400, json!({ "error": "boom" })),
            name => Reply::json(sample(name)),
        };
        api.respond(prefix, move |_| reply.clone());
    }
    api
}

/// Mounts the page `render` draws at `url` and connects one account.
pub async fn open_page<V: IntoView + 'static>(
    api: &FakeApi,
    url: &str,
    render: impl FnOnce() -> V + 'static,
) -> Mounted<<View<V> as Render>::State> {
    let host = mount_at(url, render).await;
    api.push(&app_snapshot([account_state(STEAM_ID_A)])).await;
    host
}

/// Waits until `host` shows the case `name`. What it shows on the way there is not compared.
pub async fn becomes<M: Mountable>(golden: &Golden, name: &str, host: &Mounted<M>) {
    for _ in 0..50 {
        if golden.matches(name, host) {
            return;
        }
        crate::support::sleep(std::time::Duration::from_millis(20)).await;
    }
    golden.assert(name, host);
}
