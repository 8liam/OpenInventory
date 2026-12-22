use super::config::{
    ACTIONS_CLASS, BANNER_CLASS, BANNER_ID, ICON_SIZE, MESSAGE_CLASS, SUCCESS_ICON_CLASS,
    WARNING_ICON_CLASS,
};
use crate::client::{Scope, use_account_scope, use_app_snapshot};
use crate::components::button::{Button, ButtonVariant};
use crate::icons::{self, Icon, IconRef};
use crate::stores::{SignInOutcome, dismiss_sign_in_outcome, select_account, use_sign_in_dialog};
use leptos::prelude::*;
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::outcome::{DISMISS, added, other_account, reconnected, switch_to};
use oi_core::storage::types::AccountState;

/// What there is to say about a finished sign-in.
#[derive(Clone, PartialEq)]
struct Report {
    steam_id: String,
    name: String,
    message: String,
    /// Another account signed in than the one being fixed.
    wrong_account: bool,
}

/// Nothing while the account that signed in is not among the live ones.
fn report(outcome: &SignInOutcome, accounts: &[AccountState]) -> Option<Report> {
    let name_of = |steam_id: &str| {
        let mut accounts = accounts.iter();
        let account = accounts.find(|account| account.account.steam_id == steam_id)?;
        Some(account_name(account).to_owned())
    };
    let name = name_of(&outcome.steam_id)?;
    let meant = outcome.target.as_deref();
    let other = meant
        .filter(|target| *target != outcome.steam_id)
        .and_then(name_of);
    let message = match &other {
        Some(target) => other_account(&name, target),
        None if outcome.added => added(&name),
        None => reconnected(&name),
    };
    Some(Report {
        steam_id: outcome.steam_id.clone(),
        name,
        message,
        wrong_account: other.is_some(),
    })
}

/// Says how the last sign-in from the dialog went, with a shortcut to the account it signed in.
#[component]
pub fn LoginOutcome() -> impl IntoView {
    let dialog = use_sign_in_dialog();
    let snapshot = use_app_snapshot();
    let report = Memo::new(move |_| {
        let dialog = dialog.read();
        report(dialog.outcome.as_ref()?, &snapshot.read().accounts)
    });
    let said = Memo::new(move |_| report.read().is_some());
    let message = move || report.read().as_ref().map(|report| report.message.clone());
    view! {
        // Always mounted, so screen readers announce the message when it appears.
        <p role="status" class="sr-only">
            {message}
        </p>
        {move || said.get().then(|| view! { <Banner report=report /> })}
    }
}

#[component]
fn Banner(report: Memo<Option<Report>>) -> impl IntoView {
    let scope = use_account_scope();
    let message = move || report.read().as_ref().map(|report| report.message.clone());
    let wrong_account = Memo::new(move |_| {
        report
            .read()
            .as_ref()
            .is_some_and(|report| report.wrong_account)
    });
    let icon = Signal::derive(move || -> IconRef {
        if wrong_account.get() {
            &icons::TRIANGLE_ALERT
        } else {
            &icons::CIRCLE_CHECK
        }
    });
    let icon_class = move || {
        if wrong_account.get() {
            WARNING_ICON_CLASS
        } else {
            SUCCESS_ICON_CLASS
        }
    };
    let elsewhere = Memo::new(move |_| {
        let report = report.read();
        let shown = |report: &Report| matches!(&*scope.read(), Some(Scope::One(id)) if *id == report.steam_id);
        report.as_ref().is_some_and(|report| !shown(report))
    });
    let view_account = move |_| {
        if let Some(report) = report.get_untracked() {
            select_account(&report.steam_id);
        }
        dismiss_sign_in_outcome();
    };
    let switch = move || {
        let label = move || report.read().as_ref().map(|report| switch_to(&report.name));
        elsewhere.get().then(|| {
            view! {
                <Button small=true on:click=view_account>
                    {label}
                </Button>
            }
        })
    };
    view! {
        <div id=BANNER_ID role="group" aria-label=message tabindex="-1" class=BANNER_CLASS>
            <p class=MESSAGE_CLASS aria-hidden="true">
                <Icon icon=icon size=ICON_SIZE class=Signal::derive(move || icon_class().to_owned()) />
                {message}
            </p>
            <div class=ACTIONS_CLASS>
                {switch}
                <Button
                    small=true
                    variant=ButtonVariant::Ghost
                    on:click=|_| dismiss_sign_in_outcome()
                >
                    {DISMISS}
                </Button>
            </div>
        </div>
    }
}
