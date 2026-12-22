use super::types::AccountLabel;
use crate::copy::accounts::{FALLBACK_NAME, labels, status};
use crate::storage::types::{AccountState, AuthStatus};

/// What to call an account in the UI: its Steam persona name, or a generic name until Steam
/// reports one.
pub fn account_name(account: &AccountState) -> &str {
    account.display_name.as_deref().unwrap_or(FALLBACK_NAME)
}

pub const fn label_text(label: AccountLabel) -> &'static str {
    match label {
        AccountLabel::Main => labels::MAIN,
        AccountLabel::Trade => labels::TRADE,
        AccountLabel::Alt => labels::ALT,
    }
}

/// Name plus label, e.g. `bossman · Trade`; what search matches against.
pub fn account_text(account: &AccountState) -> String {
    let name = account_name(account);
    match account.account.label {
        Some(label) => format!("{name} · {}", label_text(label)),
        None => name.to_owned(),
    }
}

/// Short state of an account's connection, for lists and the switcher.
pub const fn auth_status_text(auth: AuthStatus) -> &'static str {
    match auth {
        AuthStatus::Ready => status::READY,
        AuthStatus::Idle => status::IDLE,
        AuthStatus::Connecting => status::CONNECTING,
        AuthStatus::Error => status::ERROR,
        AuthStatus::QrPending => status::QR_PENDING,
        AuthStatus::SignedOut => status::SIGNED_OUT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::types::Account;
    use crate::storage::types::{AuthState, StorageSnapshot, TransferState};

    fn account(display_name: Option<&str>, label: Option<AccountLabel>) -> AccountState {
        AccountState {
            account: Account {
                steam_id: "7".to_owned(),
                label,
                added_at: 0,
            },
            display_name: display_name.map(str::to_owned),
            snapshot: StorageSnapshot {
                auth: AuthState::Idle,
                units: Vec::new(),
                loading_units: false,
                transfer: TransferState::Idle,
                sync_error: None,
                revision: 0,
            },
        }
    }

    #[test]
    fn search_text_is_the_persona_name_then_the_label() {
        let labelled = account(Some("bossman"), Some(AccountLabel::Trade));
        assert_eq!(account_text(&labelled), "bossman · Trade");
        assert_eq!(account_text(&account(Some("bossman"), None)), "bossman");
    }

    #[test]
    fn a_name_steam_has_not_reported_yet_is_generic() {
        assert_eq!(account_name(&account(None, None)), "Steam account");
    }

    #[test]
    fn each_connection_state_has_its_own_text() {
        assert_eq!(auth_status_text(AuthStatus::Ready), "Connected");
        assert_eq!(
            auth_status_text(AuthStatus::QrPending),
            "Waiting for approval"
        );
        assert_eq!(auth_status_text(AuthStatus::Error), "Needs attention");
    }
}
