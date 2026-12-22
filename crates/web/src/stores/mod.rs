//! State the whole app shares. Each store is a `static`, read like any signal and changed only
//! through the functions beside it.

mod organiser_rules;
mod selected_account;
mod settings;
mod store;
mod theme;
mod view_mode;

pub use organiser_rules::{OrganiserRules, RuleMove, use_organiser_rules};
pub use selected_account::{SELECTED_ACCOUNT, SelectedAccount, select_account};
pub use settings::{SETTINGS, float_threshold, init_theme, reset_settings, update_settings};
pub use store::{Persisted, Store};
pub use view_mode::VIEW_MODE;
