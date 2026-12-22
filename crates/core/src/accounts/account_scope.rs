use super::config::ALL_ACCOUNTS;

/// Which account(s) the UI is looking at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountScope<'a> {
    /// Every tracked account.
    All,
    /// One account, by SteamID.
    One(&'a str),
}

impl<'a> AccountScope<'a> {
    /// The scope as the API's `account=` parameter and the remembered choice spell it.
    pub const fn as_str(self) -> &'a str {
        match self {
            Self::All => ALL_ACCOUNTS,
            Self::One(id) => id,
        }
    }

    /// The account ids the scope covers.
    pub fn account_ids(self, account_ids: &'a [String]) -> Vec<&'a str> {
        match self {
            Self::All => account_ids.iter().map(String::as_str).collect(),
            Self::One(id) => vec![id],
        }
    }

    /// `path` with the `account=` the API requires.
    pub fn scoped_path(self, path: &str) -> String {
        let separator = if path.contains('?') { '&' } else { '?' };
        format!("{path}{separator}account={}", self.as_str())
    }
}

/// The scope to show for a remembered choice; `None` when no account exists. A choice that no
/// longer exists (account removed) falls back to the first account.
pub fn resolve_scope<'a>(
    selected: Option<&str>,
    account_ids: &'a [String],
) -> Option<AccountScope<'a>> {
    let first = account_ids.first()?;
    if selected == Some(ALL_ACCOUNTS) && account_ids.len() > 1 {
        return Some(AccountScope::All);
    }
    let kept = account_ids.iter().find(|id| selected == Some(id.as_str()));
    Some(AccountScope::One(kept.unwrap_or(first)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "76561190000000001";
    const B: &str = "76561190000000002";

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn a_remembered_account_that_still_exists_is_kept() {
        assert_eq!(
            resolve_scope(Some(B), &ids(&[A, B])),
            Some(AccountScope::One(B))
        );
    }

    #[test]
    fn a_removed_or_unknown_account_falls_back_to_the_first_one() {
        assert_eq!(
            resolve_scope(Some(B), &ids(&[A])),
            Some(AccountScope::One(A))
        );
        assert_eq!(
            resolve_scope(None, &ids(&[A, B])),
            Some(AccountScope::One(A))
        );
    }

    #[test]
    fn all_needs_more_than_one_account_to_mean_anything() {
        assert_eq!(
            resolve_scope(Some("all"), &ids(&[A, B])),
            Some(AccountScope::All)
        );
        assert_eq!(
            resolve_scope(Some("all"), &ids(&[A])),
            Some(AccountScope::One(A))
        );
    }

    #[test]
    fn no_accounts_means_no_scope() {
        assert_eq!(resolve_scope(Some(A), &[]), None);
    }

    #[test]
    fn all_expands_to_every_account_and_one_to_itself() {
        let both = ids(&[A, B]);
        assert_eq!(AccountScope::All.account_ids(&both), [A, B]);
        assert_eq!(AccountScope::One(B).account_ids(&both), [B]);
    }

    #[test]
    fn a_scoped_path_joins_any_query_it_already_has() {
        assert_eq!(
            AccountScope::All.scoped_path("/api/items"),
            "/api/items?account=all"
        );
        assert_eq!(
            AccountScope::One("7").scoped_path("/api/items?currency=USD"),
            "/api/items?currency=USD&account=7"
        );
    }
}
