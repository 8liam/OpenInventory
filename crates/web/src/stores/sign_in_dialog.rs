use leptos::prelude::*;
use std::sync::LazyLock;

/// How the last sign-in from the dialog ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInOutcome {
    pub steam_id: String,
    /// True when the account wasn't tracked before.
    pub added: bool,
    /// The account the dialog was opened to fix, if any.
    pub target: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignInDialog {
    pub open: bool,
    /// The account being signed in again, or `None` when one is being added.
    pub target: Option<String>,
    pub outcome: Option<SignInOutcome>,
}

/// Lets the switcher, the settings page and the status panels open the one sign-in dialog.
static SIGN_IN_DIALOG: LazyLock<ArcRwSignal<SignInDialog>> = LazyLock::new(ArcRwSignal::default);

pub fn use_sign_in_dialog() -> Signal<SignInDialog> {
    SIGN_IN_DIALOG.clone().into()
}

pub fn open_add_account() {
    SIGN_IN_DIALOG.set(SignInDialog {
        open: true,
        ..SignInDialog::default()
    });
}

/// Opens the dialog to sign in again to an account that is tracked already.
pub fn open_reauth(steam_id: &str) {
    SIGN_IN_DIALOG.set(SignInDialog {
        open: true,
        target: Some(steam_id.to_owned()),
        outcome: None,
    });
}

pub fn close_sign_in_dialog() {
    SIGN_IN_DIALOG.update(|dialog| dialog.open = false);
}

/// Closes the dialog and keeps what came of it, for the banner to announce.
pub fn finish_sign_in(steam_id: String, added: bool) {
    SIGN_IN_DIALOG.update(|dialog| {
        dialog.open = false;
        dialog.outcome = Some(SignInOutcome {
            steam_id,
            added,
            target: dialog.target.clone(),
        });
    });
}

pub fn dismiss_sign_in_outcome() {
    SIGN_IN_DIALOG.update(|dialog| dialog.outcome = None);
}
