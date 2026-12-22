use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B, account_state, storage_snapshot};
use leptos::prelude::*;
use oi_core::storage::types::{AccountState, AuthState, StorageSnapshot, TransferState};
use oi_web::stores::{SELECTED_ACCOUNT, SignInDialog, use_sign_in_dialog};

pub fn account(steam_id: &str, name: &str, snapshot: StorageSnapshot) -> AccountState {
    AccountState {
        display_name: Some(name.to_owned()),
        snapshot,
        ..account_state(steam_id)
    }
}

pub fn alpha() -> AccountState {
    account(STEAM_ID_A, "Alpha", storage_snapshot())
}

pub fn bravo() -> AccountState {
    account(STEAM_ID_B, "Bravo", storage_snapshot())
}

pub fn with_auth(account: AccountState, auth: AuthState) -> AccountState {
    let snapshot = StorageSnapshot {
        auth,
        ..account.snapshot
    };
    AccountState {
        snapshot,
        ..account
    }
}

pub fn login_failed() -> AuthState {
    AuthState::Error {
        message: "Login failed".to_owned(),
    }
}

pub fn connecting(detail: &str) -> AuthState {
    AuthState::Connecting {
        detail: detail.to_owned(),
    }
}

pub fn sync_failed(account: AccountState, loading_units: bool) -> AccountState {
    let snapshot = StorageSnapshot {
        sync_error: Some("boom".to_owned()),
        loading_units,
        ..account.snapshot
    };
    AccountState {
        snapshot,
        ..account
    }
}

pub fn with_transfer(account: AccountState, transfer: TransferState) -> AccountState {
    let snapshot = StorageSnapshot {
        transfer,
        ..account.snapshot
    };
    AccountState {
        snapshot,
        ..account
    }
}

/// The account the user picked, as it is stored.
pub fn selected() -> Option<String> {
    SELECTED_ACCOUNT.with_untracked(|selected| selected.as_deref().map(str::to_owned))
}

/// What the sign-in dialog was asked to do.
pub fn dialog() -> SignInDialog {
    // The signal needs an owner to live in, which goes right after the read.
    Owner::new().with(|| use_sign_in_dialog().get_untracked())
}
