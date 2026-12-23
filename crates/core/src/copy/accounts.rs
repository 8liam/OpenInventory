use std::borrow::Borrow;

strings! {
    /// The name shown until Steam reports one.
    FALLBACK_NAME = "Steam account";
    SWITCHER_LABEL = "Account";
    ALL = "All accounts";
    ADD = "Add account";
    ADD_TITLE = "Add a Steam account";
    ADD_BODY = "Scan the code with the Steam mobile app on the account you want to add. Each account keeps its own login and its own connection.";
    TRY_AGAIN = "Show a new QR code";
    UNLABELLED = "No label";
    SETTINGS_TITLE = "Steam accounts";
    SETTINGS_BODY = "Every account signs in on its own and connects to CS2 only when you use it. Labels are for filtering.";
    REMOVE = "Remove";
    LABEL_SAVING = "Saving…";
    REMOVE_WARNING = "This signs the account out of OpenInventory.";
    REMOVE_CHECKBOX = "I understand this account will be signed out";
    REMOVE_CONFIRM = "Remove account";
    REMOVE_WORKING = "Removing…";
    CANCEL = "Cancel";
    RECONNECT = "Reconnect";
    RECONNECTING = "Reconnecting…";
    CONNECTING = "Connecting to Steam…";
    SIGN_IN_AGAIN = "Sign in again";
    CHOOSE_ONE_TITLE = "Choose an account";
    CHOOSE_ONE_FALLBACK = "This page shows one account at a time.";
    PARTIAL_SETTINGS = "Open settings";
    COLUMN = "Account";
    FILTER_ALL = "All accounts";
    MIXED_ACCOUNTS = "Select items from one account at a time to move them.";
}

pub const REMOVE_EFFECTS: [&str; 3] = [
    "Its saved Steam login and cached storage unit contents are deleted from this computer.",
    "Its value and case history stay in the database and come back if you add the account again.",
    "Nothing changes in Steam or in the game.",
];

pub fn all_summary(count: usize, attention: usize) -> String {
    if attention == 0 {
        return format!("{count} accounts · All connected");
    }
    let verb = if attention == 1 { "needs" } else { "need" };
    format!("{count} accounts · {attention} {verb} attention")
}

pub fn option_hint(label: Option<&str>, status: &str) -> String {
    match label {
        Some(label) if !label.is_empty() => format!("{label} · {status}"),
        _ => status.to_owned(),
    }
}

pub fn reauth_title(name: &str) -> String {
    format!("Sign in to {name} again")
}

pub fn reauth_body(name: &str) -> String {
    format!(
        "Scan the code with the Steam mobile app signed in to {name}. Its saved login is replaced; its label and history stay."
    )
}

pub mod outcome {
    strings! {
        DISMISS = "Dismiss";
    }

    pub fn added(name: &str) -> String {
        format!("Added {name}.")
    }

    pub fn reconnected(name: &str) -> String {
        format!("Signed in to {name} again.")
    }

    pub fn other_account(name: &str, target: &str) -> String {
        format!(
            "Signed in as {name}, not {target}. Sign in again from {target}'s Steam app to reconnect it."
        )
    }

    pub fn switch_to(name: &str) -> String {
        format!("View {name}")
    }
}

pub mod labels {
    strings! {
        MAIN = "Main";
        TRADE = "Trade";
        ALT = "Alt";
    }
}

pub fn label_aria(name: &str) -> String {
    format!("Label for {name}")
}

pub fn remove_aria(name: &str) -> String {
    format!("Remove {name}")
}

pub fn remove_title(name: &str) -> String {
    format!("Remove {name}?")
}

pub mod status {
    strings! {
        READY = "Connected";
        IDLE = "Not connected yet";
        CONNECTING = "Connecting";
        ERROR = "Needs attention";
        SIGNED_OUT = "Signed out";
        QR_PENDING = "Waiting for approval";
    }
}

pub fn not_ready_title(name: &str) -> String {
    format!("{name} isn't connected")
}

/// Why the page needs one account, by route; read-only pages say so instead of warning about moves.
/// A route without its own reason uses [`CHOOSE_ONE_FALLBACK`].
pub fn choose_one_body(route: &str) -> &'static str {
    match route {
        "/storage" => {
            "Storage units belong to one account, so moves and renames always go to the account you pick."
        }
        "/terminals" => {
            "Terminal offers and activations belong to one account. Pick the one whose Terminals you want to see."
        }
        "/tradeup" => {
            "The calculator reads one account's skins at a time. It's read-only: nothing is traded or moved."
        }
        "/cases" => {
            "Case openings are recorded per account. Pick the one whose history you want to see."
        }
        _ => CHOOSE_ONE_FALLBACK,
    }
}

pub fn partial_notice<S: Borrow<str>>(names: &[S]) -> String {
    let (verb, owner) = if names.len() == 1 {
        ("isn't", "its")
    } else {
        ("aren't", "their")
    };
    let names = names.join(", ");
    format!("{names} {verb} connected, so {owner} items are left out of this view.")
}

pub fn filter_label(label: &str) -> String {
    format!("Label: {label}")
}

pub fn banner_for(name: &str, text: &str) -> String {
    format!("{name}: {text}")
}
