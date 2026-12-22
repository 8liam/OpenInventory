//! Steam's result codes, with the names steam-user puts in its error messages.

use std::fmt;

/// A raw EResult. Codes Steam adds later are kept as they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EResult(pub i32);

impl EResult {
    pub const INVALID: Self = Self(0);
    pub const OK: Self = Self(1);
    pub const FAIL: Self = Self(2);
    pub const NO_CONNECTION: Self = Self(3);
    pub const SERVICE_UNAVAILABLE: Self = Self(20);
    pub const LOGON_SESSION_REPLACED: Self = Self(34);
    pub const TRY_ANOTHER_CM: Self = Self(48);
    pub const BAD_RESPONSE: Self = Self(76);

    #[must_use]
    pub fn code(self) -> i32 {
        self.0
    }

    #[must_use]
    pub fn name(self) -> Option<&'static str> {
        let index = NAMES
            .binary_search_by_key(&self.0, |(code, _)| *code)
            .ok()?;
        NAMES.get(index).map(|(_, name)| *name)
    }
}

/// The name, or the number when it has none.
impl fmt::Display for EResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.name() {
            Some(name) => f.write_str(name),
            None => write!(f, "{}", self.0),
        }
    }
}

/// Sorted by code.
const NAMES: &[(i32, &str)] = &[
    (0, "Invalid"),
    (1, "OK"),
    (2, "Fail"),
    (3, "NoConnection"),
    (5, "InvalidPassword"),
    (6, "LoggedInElsewhere"),
    (7, "InvalidProtocolVer"),
    (8, "InvalidParam"),
    (9, "FileNotFound"),
    (10, "Busy"),
    (11, "InvalidState"),
    (12, "InvalidName"),
    (13, "InvalidEmail"),
    (14, "DuplicateName"),
    (15, "AccessDenied"),
    (16, "Timeout"),
    (17, "Banned"),
    (18, "AccountNotFound"),
    (19, "InvalidSteamID"),
    (20, "ServiceUnavailable"),
    (21, "NotLoggedOn"),
    (22, "Pending"),
    (23, "EncryptionFailure"),
    (24, "InsufficientPrivilege"),
    (25, "LimitExceeded"),
    (26, "Revoked"),
    (27, "Expired"),
    (28, "AlreadyRedeemed"),
    (29, "DuplicateRequest"),
    (30, "AlreadyOwned"),
    (31, "IPNotFound"),
    (32, "PersistFailed"),
    (33, "LockingFailed"),
    (34, "LogonSessionReplaced"),
    (35, "ConnectFailed"),
    (36, "HandshakeFailed"),
    (37, "IOFailure"),
    (38, "RemoteDisconnect"),
    (39, "ShoppingCartNotFound"),
    (40, "Blocked"),
    (41, "Ignored"),
    (42, "NoMatch"),
    (43, "AccountDisabled"),
    (44, "ServiceReadOnly"),
    (45, "AccountNotFeatured"),
    (46, "AdministratorOK"),
    (47, "ContentVersion"),
    (48, "TryAnotherCM"),
    (49, "PasswordRequiredToKickSession"),
    (50, "AlreadyLoggedInElsewhere"),
    (51, "Suspended"),
    (52, "Cancelled"),
    (53, "DataCorruption"),
    (54, "DiskFull"),
    (55, "RemoteCallFailed"),
    (56, "PasswordUnset"),
    (57, "ExternalAccountUnlinked"),
    (58, "PSNTicketInvalid"),
    (59, "ExternalAccountAlreadyLinked"),
    (60, "RemoteFileConflict"),
    (61, "IllegalPassword"),
    (62, "SameAsPreviousValue"),
    (63, "AccountLogonDenied"),
    (64, "CannotUseOldPassword"),
    (65, "InvalidLoginAuthCode"),
    (66, "AccountLogonDeniedNoMail"),
    (67, "HardwareNotCapableOfIPT"),
    (68, "IPTInitError"),
    (69, "ParentalControlRestricted"),
    (70, "FacebookQueryError"),
    (71, "ExpiredLoginAuthCode"),
    (72, "IPLoginRestrictionFailed"),
    (73, "AccountLockedDown"),
    (74, "AccountLogonDeniedVerifiedEmailRequired"),
    (75, "NoMatchingURL"),
    (76, "BadResponse"),
    (77, "RequirePasswordReEntry"),
    (78, "ValueOutOfRange"),
    (79, "UnexpectedError"),
    (80, "Disabled"),
    (81, "InvalidCEGSubmission"),
    (82, "RestrictedDevice"),
    (83, "RegionLocked"),
    (84, "RateLimitExceeded"),
    (85, "AccountLoginDeniedNeedTwoFactor"),
    (86, "ItemDeleted"),
    (87, "AccountLoginDeniedThrottle"),
    (88, "TwoFactorCodeMismatch"),
    (89, "TwoFactorActivationCodeMismatch"),
    (90, "AccountAssociatedToMultiplePartners"),
    (91, "NotModified"),
    (92, "NoMobileDevice"),
    (93, "TimeNotSynced"),
    (94, "SMSCodeFailed"),
    (95, "AccountLimitExceeded"),
    (96, "AccountActivityLimitExceeded"),
    (97, "PhoneActivityLimitExceeded"),
    (98, "RefundToWallet"),
    (99, "EmailSendFailure"),
    (100, "NotSettled"),
    (101, "NeedCaptcha"),
    (102, "GSLTDenied"),
    (103, "GSOwnerDenied"),
    (104, "InvalidItemType"),
    (105, "IPBanned"),
    (106, "GSLTExpired"),
    (107, "InsufficientFunds"),
    (108, "TooManyPending"),
    (109, "NoSiteLicensesFound"),
    (110, "WGNetworkSendExceeded"),
    (111, "AccountNotFriends"),
    (112, "LimitedUserAccount"),
    (113, "CantRemoveItem"),
    (114, "AccountDeleted"),
    (115, "ExistingUserCancelledLicense"),
    (116, "CommunityCooldown"),
    (117, "NoLauncherSpecified"),
    (118, "MustAgreeToSSA"),
    (119, "LauncherMigrated"),
    (120, "SteamRealmMismatch"),
    (121, "InvalidSignature"),
    (122, "ParseFailure"),
    (123, "NoVerifiedPhone"),
    (124, "InsufficientBattery"),
    (125, "ChargerRequired"),
    (126, "CachedCredentialInvalid"),
    (127, "PhoneNumberIsVOIP"),
    (128, "NotSupported"),
    (129, "FamilySizeLimitExceeded"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn names_match_steam_user() {
        let golden: BTreeMap<i32, String> =
            serde_json::from_str(include_str!("../../../fixtures/golden/steam/eresults.json"))
                .unwrap();
        for code in -5..200 {
            assert_eq!(
                EResult(code).name(),
                golden.get(&code).map(String::as_str),
                "{code}"
            );
        }
    }

    #[test]
    fn unknown_codes_show_their_number() {
        assert_eq!(EResult(9999).to_string(), "9999");
        assert_eq!(
            EResult::LOGON_SESSION_REPLACED.to_string(),
            "LogonSessionReplaced"
        );
    }
}
