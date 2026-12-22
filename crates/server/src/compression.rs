//! Gzip for large text bodies.

use std::io::Write;

use bytes::Bytes;
use flate2::Compression;
use flate2::write::GzEncoder;

use crate::blocking;
use crate::config::{TTF_CONTENT_TYPE, WASM_CONTENT_TYPE};

/// Bodies at or below this size cost more to compress than they save.
const MIN_BYTES: usize = 1024;
const GZIP: &str = "gzip";
pub const BROTLI: &str = "br";
const ANY_ENCODING: &str = "*";
/// Text-like payloads shrink, and so do the web app's WebAssembly and its plain fonts; images and
/// WOFF2 fonts are already compressed.
const COMPRESSIBLE_TYPES: [&str; 5] = [
    "text/",
    "application/json",
    "image/svg+xml",
    WASM_CONTENT_TYPE,
    TTF_CONTENT_TYPE,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedBody {
    pub body: Bytes,
    /// Value for the Content-Encoding header, when the body was compressed.
    pub encoding: Option<&'static str>,
}

/// Whether an Accept-Encoding header lists `encoding` (or `*`) and does not refuse it with `q=0`.
pub fn accepts(accept_encoding: Option<&str>, encoding: &str) -> bool {
    accept_encoding.is_some_and(|header| header.split(',').any(|entry| offers(entry, encoding)))
}

fn offers(entry: &str, encoding: &str) -> bool {
    let (name, weight) = match entry.split_once(';') {
        Some((name, parameters)) => (name, Some(parameters)),
        None => (entry, None),
    };
    // Browsers only ever separate entries with commas, but the TypeScript took spaces too.
    let named = name
        .split_whitespace()
        .next_back()
        .is_some_and(|name| name.eq_ignore_ascii_case(encoding) || name == ANY_ENCODING);
    named && weight.is_none_or(is_nonzero_weight)
}

fn is_nonzero_weight(parameters: &str) -> bool {
    let parameters = parameters.trim();
    let value = parameters
        .strip_prefix("q=")
        .or_else(|| parameters.strip_prefix("Q="));
    value.is_some_and(|value| {
        value.bytes().all(|b| b.is_ascii_digit() || b == b'.')
            && value.bytes().any(|b| matches!(b, b'1'..=b'9'))
    })
}

fn is_compressible(content_type: &str) -> bool {
    COMPRESSIBLE_TYPES
        .iter()
        .any(|prefix| content_type.starts_with(prefix))
}

fn gzip(body: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(body)?;
    encoder.finish()
}

/// Gzips `body` when the client accepts it and it is a large, compressible payload.
pub async fn encode_body(
    body: Bytes,
    content_type: &str,
    accept_encoding: Option<&str>,
) -> EncodedBody {
    let wanted =
        body.len() > MIN_BYTES && is_compressible(content_type) && accepts(accept_encoding, GZIP);
    if !wanted {
        return EncodedBody {
            body,
            encoding: None,
        };
    }
    let plain = body.clone();
    match blocking::run(move || gzip(&plain)).await {
        Ok(Ok(compressed)) => EncodedBody {
            body: compressed.into(),
            encoding: Some(GZIP),
        },
        failed => {
            tracing::warn!(?failed, "a body could not be compressed");
            EncodedBody {
                body,
                encoding: None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use flate2::read::GzDecoder;

    use super::*;

    const JSON_TYPE: &str = "application/json";

    fn big() -> Bytes {
        format!("{{\"rows\":\"{}\"}}", "x".repeat(4000)).into()
    }

    #[test]
    fn accept_encoding_is_parsed() {
        for accepted in [
            "gzip, deflate, br",
            "br, gzip;q=0.5",
            "*",
            "GZIP",
            "br , gzip ; q=1",
        ] {
            assert!(accepts(Some(accepted), GZIP), "{accepted}");
        }
        for refused in ["gzip;q=0", "gzip;q=0.0, br", "br, deflate", "", "xgzip"] {
            assert!(!accepts(Some(refused), GZIP), "{refused}");
        }
        assert!(!accepts(None, GZIP));
        assert!(accepts(Some("gzip, deflate, br, zstd"), BROTLI));
        assert!(!accepts(Some("gzip, br;q=0"), BROTLI));
    }

    #[tokio::test]
    async fn large_compressible_bodies_are_gzipped() {
        let font = encode_body(big(), "font/ttf", Some("gzip")).await;
        assert_eq!(font.encoding, Some("gzip"));
        let out = encode_body(big(), JSON_TYPE, Some("gzip")).await;
        assert_eq!(out.encoding, Some("gzip"));
        assert!(out.body.len() < big().len());
        let mut plain = Vec::new();
        GzDecoder::new(&out.body[..])
            .read_to_end(&mut plain)
            .unwrap();
        assert_eq!(plain, big());
    }

    #[tokio::test]
    async fn small_unaccepted_and_image_bodies_are_left_alone() {
        for (body, content_type, accepted) in [
            (Bytes::from("{}"), JSON_TYPE, Some("gzip")),
            (big(), JSON_TYPE, Some("br")),
            (big(), "image/png", Some("gzip")),
            (big(), "font/woff2", Some("gzip")),
            (big(), JSON_TYPE, None),
        ] {
            let out = encode_body(body.clone(), content_type, accepted).await;
            assert_eq!(
                out,
                EncodedBody {
                    body,
                    encoding: None
                }
            );
        }
    }
}
