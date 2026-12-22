//! Item pictures, passed on from the hosts the item data names.
//!
//! The app draws itself on a canvas, so it needs the pixels of a picture. A browser only gives
//! those out for this origin, or when the other host allows it, and Steam's image hosts don't.

use axum::http::StatusCode;
use axum::response::Response;
use bytes::Bytes;
use url::Url;

use super::app::App;
use super::config::{
    IMAGE_CACHE, IMAGE_HOST_SUFFIX, IMAGE_HOSTS, IMAGE_TIMEOUT, IMAGE_TYPES, IMAGE_URL_PARAMETER,
    MAX_IMAGE_BYTES, message,
};
use super::failure::ApiFailure;
use super::query::parameter;
use super::respond::Encoding;
use crate::http::{Fetch, FetchRequest};

pub(super) async fn answer(
    app: &App,
    url: &Url,
    encoding: &Encoding,
) -> Result<Response, ApiFailure> {
    let asked = parameter(url, IMAGE_URL_PARAMETER).filter(|asked| is_allowed(asked));
    let asked = asked.ok_or_else(|| ApiFailure::bad_request(message::INVALID_IMAGE))?;
    let Some((content_type, picture)) = load(app.http.as_ref(), asked).await else {
        let unavailable = message::IMAGE_UNAVAILABLE;
        return Err(ApiFailure::new(StatusCode::BAD_GATEWAY, unavailable));
    };
    Ok(encoding
        .body(StatusCode::OK, content_type, Some(IMAGE_CACHE), picture)
        .await)
}

/// The picture at an allowed address, with its type. A redirect counts as no picture: the
/// allowed host could name any machine this server can reach.
async fn load(http: &dyn Fetch, address: String) -> Option<(&'static str, Bytes)> {
    let request = FetchRequest::get(address, IMAGE_TIMEOUT).without_redirects();
    let answer = http.fetch(request).await.inspect_err(|error| {
        tracing::debug!(%error, "an item picture could not be loaded");
    });
    let answer = answer.ok()?;
    if !answer.is_ok() || answer.body.len() > MAX_IMAGE_BYTES {
        return None;
    }
    Some((image_type(&answer.body)?, answer.body))
}

/// Only the public hosts item data points at. Anything else would let a page use this server to
/// reach machines on its network.
fn is_allowed(address: &str) -> bool {
    let Ok(url) = Url::parse(address) else {
        return false;
    };
    let plain = url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none();
    plain
        && url
            .host_str()
            .is_some_and(|host| IMAGE_HOSTS.contains(&host) || host.ends_with(IMAGE_HOST_SUFFIX))
}

/// The type the bytes themselves show. What the other host calls them is not trusted: this origin
/// must never serve its HTML or SVG.
fn image_type(body: &[u8]) -> Option<&'static str> {
    IMAGE_TYPES
        .iter()
        .find(|(offset, magic, _)| {
            body.get(*offset..)
                .is_some_and(|rest| rest.starts_with(magic))
        })
        .map(|(_, _, content_type)| *content_type)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::{FetchResponse, Redirects};
    use crate::test_support::TestFetch;

    const PICTURE: &[u8] = b"\x89PNG\r\n\x1a\n...";

    #[tokio::test]
    async fn a_picture_is_asked_for_without_redirects_and_only_a_success_is_one() {
        for (status, expected) in [(200, Some(("image/png", PICTURE.into()))), (302, None)] {
            let http = TestFetch::new(move |_| {
                Ok(FetchResponse {
                    status,
                    url: String::new(),
                    body: PICTURE.into(),
                })
            });
            let address = "https://cdn.steamstatic.com/a.png".to_owned();
            assert_eq!(load(http.as_ref(), address).await, expected, "{status}");
            assert_eq!(http.requests()[0].redirects, Redirects::Refuse);
        }
    }

    #[test]
    fn only_the_public_item_picture_hosts_are_allowed() {
        for allowed in [
            "https://community.akamai.steamstatic.com/economy/image/abc/128fx128f",
            "https://cdn.steamstatic.com/apps/730/icons/a.png",
            "https://raw.githubusercontent.com/ByMykel/counter-strike-image-tracker/main/a.png",
        ] {
            assert!(is_allowed(allowed), "{allowed}");
        }
        for refused in [
            "http://cdn.steamstatic.com/a.png",
            "https://cdn.steamstatic.com:8443/a.png",
            "https://user@cdn.steamstatic.com/a.png",
            "https://evilsteamstatic.com/a.png",
            "https://cdn.steamstatic.com.evil.example/a.png",
            "https://127.0.0.1/a.png",
            "https://192.168.1.1/admin",
            "file:///etc/passwd",
            "/api/state",
            "",
        ] {
            assert!(!is_allowed(refused), "{refused}");
        }
    }

    #[test]
    fn the_type_comes_from_the_bytes_and_only_pictures_have_one() {
        assert_eq!(image_type(b"\x89PNG\r\n\x1a\n..."), Some("image/png"));
        assert_eq!(image_type(b"\xff\xd8\xff\xe0..."), Some("image/jpeg"));
        assert_eq!(image_type(b"RIFF\x10\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(image_type(b"<svg onload='x()'>"), None);
        assert_eq!(image_type(b"<!doctype html>"), None);
        assert_eq!(image_type(b""), None);
    }
}
