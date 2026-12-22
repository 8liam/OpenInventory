//! The browser's side of the HTTP API: requests, the live snapshot, and pages' data.

mod account_scope;
mod images;
mod page_visible;
mod recovered_focus;
mod refresh_accounts;
mod remote_data;
mod request;
mod stale_data;
mod stream;

pub use account_scope::{
    Scope, use_account_scope, use_scoped_accounts, use_scoped_path, use_single_account,
    use_single_account_id, use_single_account_label, use_storage_snapshot,
};
pub use images::{is_image_loaded, mark_image_loaded, preload_images};
pub use page_visible::use_page_visible;
pub use recovered_focus::use_restore_focus_on_recovery;
pub use refresh_accounts::{RefreshAccounts, use_refresh_accounts};
pub use remote_data::{
    PreviousPath, Remote, RemoteData, RemoteStatus, use_remote_data, use_remote_data_with,
};
pub use request::{Abort, RequestError, get_json, post_for_json, post_json};
pub use stale_data::{StaleData, StaleLoad, use_stale_data};
pub use stream::{
    retry_snapshot_connection, use_app_snapshot, use_snapshot_connection, use_snapshot_received,
};

/// Goes back to how the page starts: no snapshot, nothing cached, nothing stale. The browser
/// tests share one page, so each has to forget the one before it. Nothing may be mounted.
#[doc(hidden)]
pub fn forget_everything() {
    stream::forget();
    stale_data::forget();
    remote_data::clear_cache();
}
