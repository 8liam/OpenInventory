use super::config::{
    BODY_CLASS, BUTTON_CLASS, CARD_CLASS, CONTENT_CLASS, HEAD_CLASS, ICON_CLASS, ICON_SIZE,
    LOGO_CLASS, RELOAD, RETRY, ROOT_CLASS, TITLE_CLASS, problem_copy,
};
use crate::client::retry_snapshot_connection;
use crate::components::button::{Button, ButtonVariant};
use crate::components::logo::Logo;
use crate::dom::reload_page;
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::storage::types::SnapshotConnection;

/// The first-load stream states that get a "can't reach the server" screen instead of a skeleton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Disconnected,
    Incompatible,
}

impl Problem {
    pub const fn of(connection: SnapshotConnection) -> Option<Self> {
        match connection {
            SnapshotConnection::Disconnected => Some(Self::Disconnected),
            SnapshotConnection::Incompatible => Some(Self::Incompatible),
            SnapshotConnection::Connecting
            | SnapshotConnection::Open
            | SnapshotConnection::Reconnecting => None,
        }
    }
}

/// First load failed: say why instead of showing a skeleton forever, and offer the fix.
#[component]
pub fn ConnectionProblem(#[prop(into)] reason: Signal<Problem>) -> impl IntoView {
    let fix = move |_| match reason.get_untracked() {
        Problem::Disconnected => retry_snapshot_connection(),
        Problem::Incompatible => reload_page(),
    };
    let label = move || match reason.get() {
        Problem::Disconnected => RETRY,
        Problem::Incompatible => RELOAD,
    };
    view! {
        <div class=ROOT_CLASS>
            <div class=CONTENT_CLASS>
                <Logo class=LOGO_CLASS />
                <div role="alert" class=CARD_CLASS>
                    <div class=HEAD_CLASS>
                        <Icon icon=&icons::UNPLUG size=ICON_SIZE class=ICON_CLASS />
                        <h1 class=TITLE_CLASS>{move || problem_copy(reason.get()).0}</h1>
                    </div>
                    <p class=BODY_CLASS>{move || problem_copy(reason.get()).1}</p>
                    <Button variant=ButtonVariant::Primary class=BUTTON_CLASS on:click=fix>
                        <Icon icon=&icons::REFRESH_CW size=ICON_SIZE />
                        {label}
                    </Button>
                </div>
            </div>
        </div>
    }
}
