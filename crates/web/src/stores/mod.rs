//! State the whole app shares. Each store is a `static`, read like any signal and changed only
//! through the functions beside it.

mod organiser_rules;
mod selected_account;
mod settings;
mod sign_in_dialog;
mod store;
mod theme;
mod view_mode;

pub use organiser_rules::{OrganiserRules, RuleMove, use_organiser_rules};
pub use selected_account::{SELECTED_ACCOUNT, SelectedAccount, select_account};
pub use settings::{SETTINGS, float_threshold, init_theme, reset_settings, update_settings};
pub use sign_in_dialog::{
    SignInDialog, SignInOutcome, close_sign_in_dialog, dismiss_sign_in_outcome, finish_sign_in,
    open_add_account, open_reauth, use_sign_in_dialog,
};
pub use store::{Persisted, Store};
pub use view_mode::VIEW_MODE;
