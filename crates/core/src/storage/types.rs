//! The state the server pushes over SSE and the requests that change it.

use serde::{Deserialize, Serialize};

use crate::accounts::types::Account;
use crate::utils::string_enum;

string_enum! {
    /// Which state an account's Steam connection is in, without that state's details.
    pub enum AuthStatus {
        SignedOut = "signed-out",
        /// A tracked account that hasn't been connected yet (accounts connect on first use).
        Idle = "idle",
        QrPending = "qr-pending",
        Connecting = "connecting",
        Ready = "ready",
        Error = "error",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "status",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum AuthState {
    SignedOut,
    Idle,
    QrPending {
        qr_svg: String,
    },
    Connecting {
        detail: String,
    },
    Ready {
        /// Steam persona name; `None` until Steam reports it. The login name is never sent to
        /// the browser.
        display_name: Option<String>,
    },
    Error {
        message: String,
    },
}

impl AuthState {
    pub const fn status(&self) -> AuthStatus {
        match self {
            Self::SignedOut => AuthStatus::SignedOut,
            Self::Idle => AuthStatus::Idle,
            Self::QrPending { .. } => AuthStatus::QrPending,
            Self::Connecting { .. } => AuthStatus::Connecting,
            Self::Ready { .. } => AuthStatus::Ready,
            Self::Error { .. } => AuthStatus::Error,
        }
    }

    /// Why the connection failed, while it has.
    pub fn error_message(&self) -> Option<&str> {
        match self {
            Self::Error { message } => Some(message),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageUnit {
    pub id: String,
    pub name: String,
    pub item_count: u32,
    /// True once the unit's contents are available (live or restored from cache).
    pub loaded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferFailure {
    pub item_id: String,
    pub name: String,
    pub reason: String,
}

/// Where an organiser plan is: the step being run and how many there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanProgress {
    pub step: u32,
    pub steps: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "status",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum TransferState {
    Idle,
    Running {
        total: u32,
        done: u32,
        from_name: String,
        to_name: String,
        /// Set while an organiser plan is running; `None` for a single move.
        plan: Option<PlanProgress>,
    },
    Finished {
        total: u32,
        done: u32,
        from_name: String,
        to_name: String,
        cancelled: bool,
        failures: Vec<TransferFailure>,
        plan: Option<PlanProgress>,
    },
}

/// Moves items between the inventory and/or storage units (location ids; see
/// [`INVENTORY_LOCATION_ID`](crate::items::types::INVENTORY_LOCATION_ID)). Every mutating request
/// names the account it acts on; the server has no "current" account.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferRequest {
    pub account_id: String,
    pub from: String,
    pub to: String,
    pub item_ids: Vec<String>,
}

/// Body of requests that only name an account.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountScoped {
    pub account_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivateTerminalRequest {
    pub account_id: String,
    pub id: String,
}

/// Gives up an offer for the one after it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextOfferRequest {
    #[serde(flatten)]
    pub terminal: ActivateTerminalRequest,
    /// The offer that was on the screen. The server gives up no other. The TypeScript app does not
    /// send it, so the server also does without.
    pub offer_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameUnitRequest {
    pub account_id: String,
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetItemNoteRequest {
    pub account_id: String,
    pub id: String,
    /// Empty or whitespace-only clears the note.
    pub note: String,
}

/// Light-weight state pushed over SSE; item lists are fetched on demand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageSnapshot {
    pub auth: AuthState,
    pub units: Vec<StorageUnit>,
    /// True while storage units are being (re)loaded from the Game Coordinator.
    pub loading_units: bool,
    pub transfer: TransferState,
    /// Why the last CS2 session request failed (e.g. CS2 is running elsewhere); `None` when
    /// healthy.
    pub sync_error: Option<String>,
    /// Bumps whenever inventory or tracked contents change, to trigger refetches.
    pub revision: u64,
}

/// One tracked account and the live state of its Steam/GC connection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountState {
    #[serde(flatten)]
    pub account: Account,
    /// Steam persona name; `None` until Steam reports it.
    pub display_name: Option<String>,
    pub snapshot: StorageSnapshot,
}

/// How the most recent QR sign-in ended, so the dialog that started it can say what happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResult {
    /// Increases with every finished sign-in, so signing in to the same account twice still reads
    /// as new.
    pub sequence: u64,
    pub steam_id: String,
    /// True when the account wasn't tracked before; false when an existing one signed in again.
    pub added: bool,
}

/// Everything the browser needs to render: all accounts, plus the add-account login in progress.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub accounts: Vec<AccountState>,
    /// The QR login being run to add an account (signed-out when none is).
    pub login: AuthState,
    /// The last sign-in that finished since the server started; `None` before any has.
    pub last_login: Option<LoginResult>,
    /// Bumps whenever anything in the snapshot changes.
    pub revision: u64,
}

/// Error payload shared by every non-2xx API response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    pub error: String,
}

string_enum! {
    /// The first-load state of the server's event stream.
    pub enum SnapshotConnection {
        Connecting = "connecting",
        Open = "open",
        /// The stream failed before any snapshot arrived (server down, proxy error).
        Disconnected = "disconnected",
        /// The server answered with a snapshot this page can't read (version mismatch).
        Incompatible = "incompatible",
        /// The stream dropped after data arrived; the last snapshot stays on screen while it
        /// reconnects.
        Reconnecting = "reconnecting",
    }
}
