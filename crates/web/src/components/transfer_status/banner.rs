use super::config::{
    BANNER_CLASS, BAR_CLASS, BAR_DONE_CLASS, CANCEL, CANCEL_FAILED, CANCELLED, CANCELLING, DISMISS,
    DONE_CLASS, FAILED_CLASS, FAILURES_CLASS, ICON_SIZE, MAX_FAILURES_SHOWN, OWNER_CLASS,
    PROGRESS_LABEL, ROW_CLASS, STATUS_ICON_CLASS, TEXT_CLASS, TRACK_CLASS, finished, more_failures,
    plan_finished, plan_step, running,
};
use super::conveyor::Conveyor;
use crate::client::post_json;
use crate::components::button::Button;
use crate::dom::percent;
use crate::icons::{self, Icon, IconRef};
use crate::signals::set_if_new;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::accounts::account_names::account_name;
use oi_core::cn;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AccountScoped, AccountState, TransferFailure, TransferState};

/// How far the user's wish to stop the running transfer got.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cancelling {
    No,
    Asked,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Running,
    Finished,
}

const fn stage(transfer: &TransferState) -> Stage {
    match transfer {
        TransferState::Idle => Stage::Idle,
        TransferState::Running { .. } => Stage::Running,
        TransferState::Finished { .. } => Stage::Finished,
    }
}

/// Items moved, and items in all.
const fn progress(transfer: &TransferState) -> (u32, u32) {
    match transfer {
        TransferState::Idle => (0, 0),
        TransferState::Running { done, total, .. }
        | TransferState::Finished { done, total, .. } => (*done, *total),
    }
}

fn names(transfer: &TransferState) -> (String, String) {
    match transfer {
        TransferState::Idle => Default::default(),
        TransferState::Running {
            from_name, to_name, ..
        }
        | TransferState::Finished {
            from_name, to_name, ..
        } => (from_name.clone(), to_name.clone()),
    }
}

fn failures(transfer: &TransferState) -> &[TransferFailure] {
    match transfer {
        TransferState::Finished { failures, .. } => failures,
        TransferState::Idle | TransferState::Running { .. } => &[],
    }
}

fn headline(transfer: &TransferState) -> String {
    match transfer {
        TransferState::Idle => String::new(),
        TransferState::Running {
            total,
            done,
            from_name,
            to_name,
            plan,
        } => {
            let text = running(*done, *total, from_name, to_name);
            match plan {
                Some(plan) => format!("{text} · {}", plan_step(plan.step, plan.steps)),
                None => text,
            }
        }
        TransferState::Finished {
            total,
            done,
            to_name,
            cancelled,
            plan,
            ..
        } => {
            let text = match plan {
                Some(plan) => plan_finished(*done, *total, plan.steps),
                None => finished(*done, *total, to_name),
            };
            if *cancelled {
                format!("{text} · {CANCELLED}")
            } else {
                text
            }
        }
    }
}

/// Banner for one account's running/last transfer. A running one turns into a finished one in
/// place, so focus on Cancel stays on the button as it becomes Dismiss.
#[component]
pub fn TransferBanner(
    account: Signal<AccountState>,
    /// Prefixes the banner with the account's name; set when more than one account is tracked.
    named: Memo<bool>,
) -> impl IntoView {
    let transfer = Memo::new(move |_| account.read().snapshot.transfer.clone());
    let stage = Memo::new(move |_| stage(&transfer.read()));
    let shown = Memo::new(move |_| stage.get() != Stage::Idle);
    let cancelling = RwSignal::new(Cancelling::No);
    // The banner outlives each transfer, so a finished one must not leave the next stuck
    // cancelling.
    Effect::new(move |_| {
        if stage.get() != Stage::Running {
            set_if_new(cancelling, Cancelling::No);
        }
    });
    let body = move || AccountScoped {
        account_id: account.read_untracked().account.steam_id.clone(),
    };
    let press = move |_| {
        let body = body();
        if stage.get_untracked() != Stage::Running {
            spawn_local(async move {
                // The banner stays up when this fails, and can be dismissed again.
                let _ = post_json(storage_api::TRANSFER_DISMISS, &body).await;
            });
            return;
        }
        cancelling.set(Cancelling::Asked);
        spawn_local(async move {
            let asked = post_json(storage_api::TRANSFER_CANCEL, &body).await;
            if asked.is_err() && stage.try_get_untracked() == Some(Stage::Running) {
                cancelling.try_set(Cancelling::Failed);
            }
        });
    };
    let asked = move || cancelling.get() == Cancelling::Asked;
    let button_label = move || match stage.get() {
        Stage::Running if asked() => CANCELLING,
        Stage::Running => CANCEL,
        Stage::Idle | Stage::Finished => DISMISS,
    };
    let owner = move || {
        let name = move || account_name(&account.read()).to_owned();
        named
            .get()
            .then(|| view! { <p class=OWNER_CLASS>{name}</p> })
    };
    let cancel_failed = move || {
        let failed = cancelling.get() == Cancelling::Failed;
        failed.then(|| view! { <p class=FAILED_CLASS>{CANCEL_FAILED}</p> })
    };
    let conveyor = move || {
        (stage.get() == Stage::Running).then(|| {
            let progress = Memo::new(move |_| progress(&transfer.read()));
            let names = Memo::new(move |_| names(&transfer.read()));
            view! {
                <Conveyor
                    from_name=Signal::derive(move || names.get().0)
                    to_name=Signal::derive(move || names.get().1)
                    remaining=Signal::derive(move || {
                        let (done, total) = progress.get();
                        total.saturating_sub(done)
                    })
                    moved=Signal::derive(move || progress.get().0)
                />
            }
        })
    };
    move || {
        shown.get().then(|| {
            view! {
                <div class=BANNER_CLASS>
                    {owner} <div class=ROW_CLASS>
                        <Headline transfer=transfer stage=stage />
                        <Button
                            small=true
                            disabled=Signal::derive(move || asked() && stage.get() == Stage::Running)
                            on:click=press
                        >
                            {button_label}
                        </Button>
                    </div> {cancel_failed} {conveyor} <Progress transfer=transfer stage=stage />
                    <Failures transfer=transfer />
                </div>
            }
        })
    }
}

/// The banner's sentence, behind a pulsing dot while the transfer runs and an icon after.
#[component]
fn Headline(transfer: Memo<TransferState>, stage: Memo<Stage>) -> impl IntoView {
    let failed = Memo::new(move |_| !failures(&transfer.read()).is_empty());
    let class = move || {
        let tone = if failed.get() {
            FAILED_CLASS
        } else {
            DONE_CLASS
        };
        cn!(TEXT_CLASS, (stage.get() == Stage::Finished).then_some(tone))
    };
    let mark = move || {
        if stage.get() == Stage::Running {
            return view! { <span aria-hidden="true" class="live-dot"></span> }.into_any();
        }
        let icon: IconRef = if failed.get() {
            &icons::CIRCLE_X
        } else {
            &icons::CHECK
        };
        view! { <Icon icon=icon size=ICON_SIZE class=STATUS_ICON_CLASS /> }.into_any()
    };
    view! {
        <p class=class>{mark} <span>{move || headline(&transfer.read())}</span></p>
    }
}

#[component]
fn Progress(transfer: Memo<TransferState>, stage: Memo<Stage>) -> impl IntoView {
    let progress = Memo::new(move |_| progress(&transfer.read()));
    let bar_class = move || {
        if stage.get() == Stage::Running {
            BAR_CLASS
        } else {
            BAR_DONE_CLASS
        }
    };
    let width = move || {
        let (done, total) = progress.get();
        percent(if total > 0 {
            f64::from(done) / f64::from(total) * 100.0
        } else {
            0.0
        })
    };
    view! {
        <div
            class=TRACK_CLASS
            role="progressbar"
            aria-label=PROGRESS_LABEL
            aria-valuemin="0"
            aria-valuemax=move || progress.get().1
            aria-valuenow=move || progress.get().0
        >
            <div class=bar_class style:width=width></div>
        </div>
    }
}

/// The first few items that did not move and why, and how many more there are.
#[component]
fn Failures(transfer: Memo<TransferState>) -> impl IntoView {
    move || {
        let transfer = transfer.read();
        let failures = failures(&transfer);
        let shown = failures.iter().take(MAX_FAILURES_SHOWN);
        let rows = shown
            .map(|failure| view! { <li>{format!("{}: {}", failure.name, failure.reason)}</li> })
            .collect_view();
        let hidden = failures.len().saturating_sub(MAX_FAILURES_SHOWN);
        let more = (hidden > 0).then(|| view! { <li>{more_failures(hidden)}</li> });
        (!failures.is_empty()).then(|| view! { <ul class=FAILURES_CLASS>{rows} {more}</ul> })
    }
}
