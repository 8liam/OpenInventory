//! Steam's tokens are JWTs. Their claims say whose they are and what they are for.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;

use crate::SteamId;
use crate::secret::Secret;

/// Issuer of refresh tokens. Access tokens name the refresh token they came from instead.
const REFRESH_ISSUER: &str = "steam";
/// Audience of tokens that can be turned into access tokens, so of refresh tokens.
const DERIVE_AUDIENCE: &str = "derive";
/// Audience of tokens issued to a Steam client, as opposed to a browser or the phone app.
const CLIENT_AUDIENCE: &str = "client";

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum TokenError {
    #[error("Invalid JWT")]
    Malformed,
    #[error("Not a valid Steam token")]
    NoSteamId,
    #[error("refreshToken is not a Steam refresh token")]
    NotRefreshToken,
    #[error("This refreshToken is not valid for logging in to the Steam client")]
    NotForClient,
    #[error("The provided token is a refresh token, not an access token")]
    NotAccessToken,
    #[error("This access token belongs to a different account from the set refresh token.")]
    OtherAccount,
}

#[derive(Deserialize)]
struct Claims {
    #[serde(default)]
    iss: String,
    sub: String,
    #[serde(default)]
    aud: Vec<String>,
}

impl Claims {
    fn decode(token: &str) -> Result<Self, TokenError> {
        let mut parts = token.split('.');
        let (Some(_), Some(payload), Some(_), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(TokenError::Malformed);
        };
        let json = URL_SAFE_NO_PAD
            .decode(payload.trim_end_matches('='))
            .map_err(|_| TokenError::Malformed)?;
        serde_json::from_slice(&json).map_err(|_| TokenError::Malformed)
    }

    fn steam_id(&self) -> Result<SteamId, TokenError> {
        self.sub.parse().map_err(|_| TokenError::NoSteamId)
    }

    fn is_for(&self, audience: &str) -> bool {
        self.aud.iter().any(|entry| entry == audience)
    }
}

/// The long-lived login of one account on this device. Whoever has it can use the account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshToken {
    secret: Secret,
    steam_id: SteamId,
}

impl RefreshToken {
    pub fn parse(token: impl Into<String>) -> Result<Self, TokenError> {
        let token = token.into();
        let claims = Claims::decode(&token)?;
        let steam_id = claims.steam_id()?;
        if claims.iss != REFRESH_ISSUER || !claims.is_for(DERIVE_AUDIENCE) {
            return Err(TokenError::NotRefreshToken);
        }
        if !claims.is_for(CLIENT_AUDIENCE) {
            return Err(TokenError::NotForClient);
        }
        Ok(Self {
            secret: Secret::new(token),
            steam_id,
        })
    }

    #[must_use]
    pub fn steam_id(&self) -> SteamId {
        self.steam_id
    }

    /// The token itself, for the session file and the logon message only.
    #[must_use]
    pub fn expose(&self) -> &str {
        self.secret.expose()
    }
}

/// A short-lived token derived from a refresh token. It is the value of the web login cookie.
#[derive(Debug, Clone)]
pub(crate) struct AccessToken(Secret);

impl AccessToken {
    pub(crate) fn parse(token: String, owner: SteamId) -> Result<Self, TokenError> {
        let claims = Claims::decode(&token)?;
        let steam_id = claims.steam_id()?;
        if claims.is_for(DERIVE_AUDIENCE) {
            return Err(TokenError::NotAccessToken);
        }
        if steam_id != owner {
            return Err(TokenError::OtherAccount);
        }
        Ok(Self(Secret::new(token)))
    }

    pub(crate) fn expose(&self) -> &str {
        self.0.expose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jwt(claims: &str) -> String {
        format!("e30.{}.c2ln", URL_SAFE_NO_PAD.encode(claims))
    }

    const OWNER: &str = "76561198000000001";

    #[test]
    fn reads_the_account_from_a_refresh_token() {
        let raw = jwt(r#"{"iss":"steam","sub":"76561198000000001","aud":["client","derive"]}"#);
        let token = RefreshToken::parse(raw.clone()).unwrap();
        assert_eq!(token.steam_id().to_string(), OWNER);
        assert_eq!(token.expose(), raw);
    }

    #[test]
    fn rejects_tokens_that_cannot_log_a_client_on() {
        let cases = [
            ("a.b", TokenError::Malformed),
            ("a.!.c", TokenError::Malformed),
            (
                &jwt(r#"{"iss":"steam","sub":"me","aud":["client"]}"#),
                TokenError::NoSteamId,
            ),
            (
                &jwt(r#"{"iss":"r:1","sub":"76561198000000001","aud":["client","derive"]}"#),
                TokenError::NotRefreshToken,
            ),
            (
                &jwt(r#"{"iss":"steam","sub":"76561198000000001","aud":["client"]}"#),
                TokenError::NotRefreshToken,
            ),
            (
                &jwt(r#"{"iss":"steam","sub":"76561198000000001","aud":["web","derive"]}"#),
                TokenError::NotForClient,
            ),
        ];
        for (raw, expected) in cases {
            assert_eq!(RefreshToken::parse(raw), Err(expected), "{raw}");
        }
    }

    #[test]
    fn an_access_token_must_be_one_and_belong_to_the_account() {
        let owner: SteamId = OWNER.parse().unwrap();
        let access = jwt(r#"{"iss":"r:1","sub":"76561198000000001","aud":["web"]}"#);
        assert_eq!(
            AccessToken::parse(access.clone(), owner).unwrap().expose(),
            access
        );
        let refresh = jwt(r#"{"sub":"76561198000000001","aud":["derive"]}"#);
        assert_eq!(
            AccessToken::parse(refresh, owner).unwrap_err(),
            TokenError::NotAccessToken
        );
        let other = jwt(r#"{"sub":"76561198000000002","aud":["web"]}"#);
        assert_eq!(
            AccessToken::parse(other, owner).unwrap_err(),
            TokenError::OtherAccount
        );
    }

    #[test]
    fn debug_output_hides_tokens() {
        let raw = jwt(r#"{"iss":"steam","sub":"76561198000000001","aud":["client","derive"]}"#);
        let shown = format!("{:?}", RefreshToken::parse(raw.clone()).unwrap());
        assert!(shown.contains("[redacted]"), "{shown}");
        assert!(!shown.contains(&raw), "{shown}");
    }
}
