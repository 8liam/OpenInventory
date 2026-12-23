//! Who may ask: the host, password and same-origin checks.

use axum::http::{HeaderMap, HeaderName, StatusCode, header};
use base64::Engine;
use base64::alphabet::STANDARD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use subtle::ConstantTimeEq;
use url::{Position, Url};

use super::config::message;
use super::failure::ApiFailure;
use crate::config::{JSON_CONTENT_TYPE, Password, ServerSettings, env};
use crate::host_guard::is_allowed_host;

const BASIC_SCHEME: &str = "Basic ";

/// Takes credentials with or without padding, as Node does.
const BASE64: GeneralPurpose = GeneralPurpose::new(
    &STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_padding_mode(DecodePaddingMode::Indifferent)
        .with_decode_allow_trailing_bits(true),
);

/// The header's text. Repeats are joined, so no check can pass on one copy while something else
/// goes by another.
pub(super) fn header_text(headers: &HeaderMap, name: HeaderName) -> Option<String> {
    let values: Vec<_> = headers
        .get_all(name)
        .iter()
        .map(|value| String::from_utf8_lossy(value.as_bytes()))
        .collect();
    (!values.is_empty()).then(|| values.join(", "))
}

/// A password already stops rebinding (the attacker's origin has no credentials), so the host
/// only matters without one, or where it is asked for.
pub(super) fn check_host(settings: &ServerSettings, headers: &HeaderMap) -> Result<(), ApiFailure> {
    let host = header_text(headers, header::HOST);
    let is_password_enough = settings.password.is_some() && !settings.always_check_host;
    if is_password_enough || is_allowed_host(host.as_deref(), &settings.allowed_hosts) {
        return Ok(());
    }
    Err(ApiFailure::new(
        StatusCode::FORBIDDEN,
        format!(
            "Host not allowed. Add it to {} or set {}.",
            env::ALLOWED_HOSTS,
            env::PASSWORD
        ),
    ))
}

/// Whether the request carries the password, if there is one. The user name does not matter.
pub(super) fn is_authorized(password: Option<&Password>, headers: &HeaderMap) -> bool {
    let Some(expected) = password else {
        return true;
    };
    let given = header_text(headers, header::AUTHORIZATION).and_then(|header| {
        let credentials = BASE64.decode(header.strip_prefix(BASIC_SCHEME)?).ok()?;
        let split = credentials.iter().position(|byte| *byte == b':')?;
        Some(credentials[split + 1..].to_vec())
    });
    // Without a colon there is no password, which is never the right one.
    given.is_some_and(|given| given.ct_eq(expected.expose().as_bytes()).into())
}

/// State-changing requests must come from this site. A cross-site page can send a "simple" POST
/// without a preflight, so check Origin and demand a JSON body type.
pub(super) fn check_write(headers: &HeaderMap) -> Result<(), ApiFailure> {
    if let Some(origin) = header_text(headers, header::ORIGIN) {
        let origin = Url::parse(&origin).ok();
        let origin_host = origin
            .as_ref()
            .map(|url| &url[Position::BeforeHost..Position::AfterPort]);
        // An origin that can't be read never matches, not even a missing Host.
        if origin_host.is_none() || origin_host != header_text(headers, header::HOST).as_deref() {
            return Err(ApiFailure::new(
                StatusCode::FORBIDDEN,
                message::CROSS_ORIGIN,
            ));
        }
    }
    let content_type = header_text(headers, header::CONTENT_TYPE);
    if content_type.is_some_and(|content_type| content_type.starts_with(JSON_CONTENT_TYPE)) {
        return Ok(());
    }
    Err(ApiFailure::new(
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        message::JSON_TYPE_REQUIRED,
    ))
}

#[cfg(test)]
mod tests {
    use base64::prelude::BASE64_STANDARD;

    use super::*;

    fn headers(pairs: &[(HeaderName, &str)]) -> HeaderMap {
        let pairs = pairs.iter().cloned();
        pairs
            .map(|(name, value)| (name, value.parse().unwrap()))
            .collect()
    }

    fn password(text: &str) -> Password {
        Password::new(text.to_owned())
    }

    fn is_let_in(header: &str) -> bool {
        is_authorized(
            Some(&password("p:ass wörd")),
            &headers(&[(header::AUTHORIZATION, header)]),
        )
    }

    fn basic(credentials: &str) -> String {
        format!("Basic {}", BASE64_STANDARD.encode(credentials))
    }

    #[test]
    fn only_the_whole_password_is_let_in() {
        assert!(is_let_in(&basic("openinventory:p:ass wörd")));
        assert!(is_let_in(&basic(":p:ass wörd")));
        assert!(is_let_in(basic("me:p:ass wörd").trim_end_matches('=')));
        for wrong in [
            "me:p:ass wör",
            "me:p:ass wörd ",
            "me:P:ass wörd",
            "me:",
            "p:ass wörd",
            "",
        ] {
            assert!(!is_let_in(&basic(wrong)), "{wrong}");
        }
        for malformed in ["Basic", "Basic ???", "Bearer p:ass", ""] {
            assert!(!is_let_in(malformed), "{malformed}");
        }
        assert!(!is_authorized(Some(&password("x")), &HeaderMap::new()));
        assert!(is_authorized(None, &HeaderMap::new()));
    }

    #[test]
    fn two_authorization_headers_never_pass() {
        let mut twice = HeaderMap::new();
        for credentials in ["me:right", "me:right"] {
            twice.append(header::AUTHORIZATION, basic(credentials).parse().unwrap());
        }
        assert!(!is_authorized(Some(&password("right")), &twice));
    }

    #[test]
    fn a_password_makes_up_for_an_unknown_host_unless_it_is_checked_always() {
        let is_let_by = |password: Option<Password>, always_check_host, host| {
            let settings = ServerSettings {
                password,
                always_check_host,
                ..ServerSettings::read(|_| None).unwrap()
            };
            check_host(&settings, &headers(&[(header::HOST, host)])).is_ok()
        };
        let set = || Some(password("x"));
        assert!(is_let_by(set(), false, "home.example"));
        assert!(!is_let_by(set(), true, "home.example"));
        assert!(!is_let_by(None, false, "home.example"));
        assert!(is_let_by(set(), true, "127.0.0.1:4174"));
    }

    fn status_of(pairs: &[(HeaderName, &str)]) -> u16 {
        match check_write(&headers(pairs)) {
            Ok(()) => 200,
            Err(failure) => failure.answer().0.as_u16(),
        }
    }

    #[test]
    fn a_write_must_come_from_the_host_it_goes_to() {
        let write = |host: &str, origin: &str| {
            status_of(&[
                (header::HOST, host),
                (header::ORIGIN, origin),
                (header::CONTENT_TYPE, "application/json"),
            ])
        };
        assert_eq!(write("nas:3000", "http://nas:3000"), 200);
        assert_eq!(write("nas", "https://nas"), 200);
        assert_eq!(write("[::1]:3000", "http://[::1]:3000"), 200);
        for foreign in [
            "http://evil.example",
            "http://nas",
            "http://nas:3001",
            "http://nas:3000.evil.example",
            "http://nas:3000@evil.example",
            "null",
            "",
        ] {
            assert_eq!(write("nas:3000", foreign), 403, "{foreign}");
        }
    }

    #[test]
    fn a_write_must_be_json() {
        let write = |content_type| status_of(&[(header::CONTENT_TYPE, content_type)]);
        assert_eq!(write("application/json; charset=utf-8"), 200);
        assert_eq!(write("text/plain"), 415);
        assert_eq!(write("application/x-www-form-urlencoded"), 415);
        assert_eq!(status_of(&[]), 415);
    }
}
