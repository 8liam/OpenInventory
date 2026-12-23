//! What the gateway says to the user, and the HTTP status it goes with.

pub(super) mod status {
    pub const BAD_REQUEST: u16 = 400;
    pub const NOT_FOUND: u16 = 404;
    pub const CONFLICT: u16 = 409;
    pub const INTERNAL: u16 = 500;
    pub const GATEWAY_TIMEOUT: u16 = 504;
}

pub(crate) mod message {
    /// Details of a failure of our own go to the log, not to the browser.
    pub const INTERNAL: &str = "Internal error";

    pub const NOT_CONNECTED: &str = "Not connected to Steam.";
    pub const DISCONNECTED: &str = "Disconnected from Steam.";
    pub const NO_GC: &str = "Not connected to the CS2 Game Coordinator";
    pub const NO_WEB_SESSION: &str = "Steam did not provide a web session in time.";
    pub const SIGN_IN_AGAIN: &str = "Sign in again with the QR code.";
    pub const NOT_SIGNED_OUT: &str = "The saved sign-in could not be removed from this computer, so \
        this account is still signed in. Try signing out again.";
    pub const CONNECTING_TO_STEAM: &str = "Connecting to Steam…";
    pub const CONNECTING_TO_CS2: &str = "Connecting to CS2…";

    pub const UNIT_NOT_FOUND: &str = "Storage unit not found";
    pub const RENAME_UNCONFIRMED: &str = "Steam didn't confirm the rename";

    pub const TERMINAL_NOT_FOUND: &str = "Terminal not found in your inventory";
    pub const TERMINAL_ALREADY_ACTIVE: &str = "That Terminal is already active";
    pub const ACTIVATION_UNCONFIRMED: &str = "Steam didn't confirm the activation";
    pub const OFFER_UNCONFIRMED: &str = "Steam didn't send the offer";
    pub const NO_OFFER: &str = "This Terminal has no offer yet";
    pub const FINAL_OFFER: &str = "This is the final offer";
    pub const OFFER_CHANGED: &str =
        "This Terminal has a different offer now, so nothing was given up. Look at that one first.";
    pub const OFFER_PENDING: &str = "Steam hasn't answered the last request for an offer yet, so \
        nothing was sent. Try again in a minute.";

    pub const TRANSFER_RUNNING: &str = "A transfer is already running";
    pub const SAME_PLACE: &str = "Source and destination are the same";
    pub const UNIT_NOT_LOADED: &str = "That storage unit hasn't finished loading yet";
    pub const ITEMS_GONE: &str =
        "Some of those items are no longer in the source. Refresh and try again.";
    pub const EMPTY_PLAN: &str = "The plan has no steps";
    pub const MOVE_UNCONFIRMED: &str = "The Game Coordinator did not confirm the move in time";
    pub const INVENTORY_FULL: &str = "Your inventory is full";
    pub const UNIT_FULL: &str = "The destination storage unit is full";
}

pub(super) const INVENTORY_NAME: &str = "Inventory";
/// What a failure is filed under when a whole transfer or plan could not run.
pub(super) const TRANSFER_NAME: &str = "Transfer";
pub(super) const PLAN_NAME: &str = "Plan";
