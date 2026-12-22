//! The Steam accounts the app is signed in to: their saved logins, and a gateway for each.

mod bootstrap;
mod config;
mod login_state;
mod manager;
mod session_file;
mod session_store;
mod sign_in;
mod store;

pub use bootstrap::bootstrap_accounts;
pub use config::{LEGACY_SESSION_FILE, SESSIONS_DIR};
pub(crate) use login_state::LoginState;
pub use manager::{
    AccountManager, AccountManagerOptions, AccountsError, CreateGateway, CreateSignIn, ReadyAccount,
};
pub use session_file::{SavedSession, SessionFile};
pub use session_store::{SessionStore, SessionStoreError};
pub use sign_in::{OnSignedIn, SignIn, SteamSignIn};
pub use store::{AccountStore, StoreError, StoredUnit, login_cooldown_key};
