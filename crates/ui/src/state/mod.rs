//! What the interface shows, apart from the pages' own choices: the live snapshot, the settings,
//! and data fetched from the server.

mod accounts;
mod actions;
mod app_state;
mod cache;
mod refresh;
mod remote;
mod route;
mod schedule;
mod terminals;

pub use accounts::Scope;
pub use actions::{AccountAction, ActionState};
pub use app_state::{AppState, StaleLoad, post};
pub use refresh::RefreshAccounts;
pub use remote::{Remote, RemoteData};
pub use route::Route;
pub use terminals::{Offer, activate_terminal, ask_for_offer};
