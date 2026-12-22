//! Web login: the refresh token buys an access token, which is the steamcommunity.com cookie.

use std::fmt::Write;

use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_auth_steamclient::{
    CAuthentication_AccessToken_GenerateForApp_Request,
    CAuthentication_AccessToken_GenerateForApp_Response, ETokenRenewalType,
};
use steam_vent_proto_steam::steammessages_base::CMsgProtoBufHeader;
use tokio::time::Instant;

use super::config::{
    ACCESS_TOKEN_METHOD, ACCESS_TOKEN_TTL, CLIENT_SESSION_ID_BYTES, SESSION_ID_BYTES,
};
use super::{CookieReply, SteamError};
use crate::net::config::REALM;
use crate::net::{FrameError, Link, NetMessage};
use crate::secret::Secret;
use crate::token::AccessToken;
use crate::{EResult, RefreshToken, SteamId};

/// `name=value` cookies that log a browser in as the account. `Debug` hides them.
#[derive(Debug, Clone)]
pub struct WebCookies(Vec<Secret>);

impl WebCookies {
    /// steamLoginSecure, sessionid and clientsessionid, each as `name=value`.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(Secret::expose)
    }

    fn new(steam_id: SteamId, token: &AccessToken) -> Result<Self, SteamError> {
        let login = encode_component(&format!("{steam_id}||{}", token.expose()));
        Ok(Self(vec![
            Secret::new(format!("steamLoginSecure={login}")),
            Secret::new(format!("sessionid={}", random_hex::<SESSION_ID_BYTES>()?)),
            Secret::new(format!(
                "clientsessionid={}",
                random_hex::<CLIENT_SESSION_ID_BYTES>()?
            )),
        ]))
    }
}

fn random_hex<const N: usize>() -> Result<String, SteamError> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| SteamError::NoRandomness)?;
    let mut hex = String::with_capacity(N * 2);
    for byte in bytes {
        // Writing to a String cannot fail.
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

/// JavaScript's `encodeURIComponent`.
fn encode_component(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(byte.into());
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// Turns cookie requests into at most one token request at a time.
pub(super) struct CookieJar<'a> {
    refresh_token: &'a RefreshToken,
    fresh: Option<(AccessToken, Instant)>,
    last_job: u64,
    /// Callers waiting for the token request in flight.
    waiting: Vec<CookieReply>,
}

impl<'a> CookieJar<'a> {
    pub(super) fn new(refresh_token: &'a RefreshToken) -> Self {
        Self {
            refresh_token,
            fresh: None,
            last_job: 0,
            waiting: Vec::new(),
        }
    }

    fn bake(&self, token: &AccessToken) -> Result<WebCookies, SteamError> {
        WebCookies::new(self.refresh_token.steam_id(), token)
    }

    pub(super) fn request(&mut self, link: &Link, reply: CookieReply) -> Result<(), FrameError> {
        if let Some((token, since)) = &self.fresh
            && since.elapsed() <= ACCESS_TOKEN_TTL
        {
            // The caller may have given up; that is its business.
            let _ = reply.send(self.bake(token));
            return Ok(());
        }
        // Callers that timed out don't count as a request in flight.
        self.waiting.retain(|waiting| !waiting.is_closed());
        self.waiting.push(reply);
        if self.waiting.len() > 1 {
            return Ok(());
        }
        self.last_job += 1;
        let request = CAuthentication_AccessToken_GenerateForApp_Request {
            refresh_token: Some(self.refresh_token.expose().to_owned()),
            steamid: Some(self.refresh_token.steam_id().get()),
            renewal_type: Some(ETokenRenewalType::k_ETokenRenewalType_None.into()),
            ..Default::default()
        };
        let header = CMsgProtoBufHeader {
            jobid_source: Some(self.last_job),
            target_job_name: Some(ACCESS_TOKEN_METHOD.to_owned()),
            realm: Some(REALM),
            ..Default::default()
        };
        link.send(EMsg::k_EMsgServiceMethodCallFromClient, &request, header)
    }

    /// Whether this message was the answer to our token request.
    pub(super) fn answer(&mut self, message: &NetMessage) -> bool {
        if self.waiting.is_empty() || message.header.jobid_target() != self.last_job {
            return false;
        }
        let token = self.read_token(message);
        for reply in std::mem::take(&mut self.waiting) {
            let _ = reply.send(token.clone().and_then(|token| self.bake(&token)));
        }
        self.fresh = token.ok().map(|token| (token, Instant::now()));
        true
    }

    fn read_token(&self, message: &NetMessage) -> Result<AccessToken, SteamError> {
        let eresult = EResult(message.header.eresult());
        if eresult != EResult::OK {
            return Err(SteamError::Refused(eresult));
        }
        let response: CAuthentication_AccessToken_GenerateForApp_Response = message.decode()?;
        let token = response.access_token.unwrap_or_default();
        Ok(AccessToken::parse(token, self.refresh_token.steam_id())?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_what_encode_uri_component_escapes() {
        assert_eq!(
            encode_component("76||a.b-c_d;é="),
            "76%7C%7Ca.b-c_d%3B%C3%A9%3D"
        );
    }
}
