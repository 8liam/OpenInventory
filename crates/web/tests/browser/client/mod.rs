//! `src/client` and the stores beside it, against a server that says what each test needs.

mod accounts;
mod images;
mod organiser_rules;
mod remote_data;
mod remote_data_failures;
mod requests;
mod storage_page;
mod stream;
mod tradeup_finder_path;

use leptos::prelude::*;
use oi_web::client::{PreviousPath, Remote, RemoteData, use_remote_data_with};
use serde::de::DeserializeOwned;

/// Longer than a new revision waits before it is fetched.
pub const REVISION_FETCHED: std::time::Duration = std::time::Duration::from_millis(750);

/// What a page asks for, and what it got: the two ends of `use_remote_data`.
#[derive(Clone, Copy)]
struct Probe {
    path: RwSignal<Option<String>>,
    revision: RwSignal<u64>,
}

impl Probe {
    fn at(path: &str) -> Self {
        Self {
            path: RwSignal::new(Some(path.to_owned())),
            revision: RwSignal::new(1),
        }
    }

    fn go_to(self, path: &str) {
        self.path.set(Some(path.to_owned()));
    }

    /// Text that says what the page would show.
    fn view(self, previous: PreviousPath) -> impl IntoView {
        let remote: Remote<String> = use_remote_data_with(self.path, self.revision, previous);
        view! {
            <p>{move || described(&remote.data().get())}</p>
            <button on:click=move |_| remote.retry().run(())>"retry"</button>
        }
    }

    fn render(self) -> impl IntoView {
        self.view(PreviousPath::Keep)
    }
}

fn described<T: DeserializeOwned + std::fmt::Display>(data: &RemoteData<T>) -> String {
    match data {
        RemoteData::Loading => "loading".to_owned(),
        RemoteData::Ready(data) => data.to_string(),
        RemoteData::Error {
            message,
            retrying: false,
        } => format!("error: {message}"),
        RemoteData::Error {
            message,
            retrying: true,
        } => format!("retrying: {message}"),
    }
}
