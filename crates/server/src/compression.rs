//! Gzip for large JSON bodies.

use std::io::Write;

use bytes::Bytes;
use flate2::Compression;
use flate2::write::GzEncoder;

use crate::blocking;

/// Bodies at or below this size cost more to compress than they save.
const MIN_BYTES: usize = 1024;
const ENCODING: &str = "gzip";
const ANY_ENCODING: &str = "*";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedBody {
    pub body: Bytes,
    /// Value for the Content-Encoding header, when the body was compressed.
    pub encoding: Option<&'static str>,
}

/// Whether an Accept-Encoding header lists `gzip` (or `*`) and does not refuse it with `q=0`.
pub fn accepts_gzip(accept_encoding: Option<&str>) -> bool {
    accept_encoding.is_some_and(|header| header.split(',').any(offers_gzip))
}

fn offers_gzip(entry: &str) -> bool {
    let (name, weight) = match entry.split_once(';') {
        Some((name, parameters)) => (name, Some(parameters)),
        None => (entry, None),
    };
    // Browsers only ever separate entries with commas, but the TypeScript took spaces too.
    let named = name
        .split_whitespace()
        .next_back()
        .is_some_and(|name| name.eq_ignore_ascii_case(ENCODING) || name == ANY_ENCODING);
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

fn gzip(body: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(body)?;
    encoder.finish()
}

/// Gzips `body` when the client accepts it and it is large enough.
pub async fn encode_body(body: Bytes, accept_encoding: Option<&str>) -> EncodedBody {
    if body.len() <= MIN_BYTES || !accepts_gzip(accept_encoding) {
        return EncodedBody {
            body,
            encoding: None,
        };
    }
    let plain = body.clone();
    match blocking::run(move || gzip(&plain)).await {
        Ok(Ok(compressed)) => EncodedBody {
            body: compressed.into(),
            encoding: Some(ENCODING),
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
            assert!(accepts_gzip(Some(accepted)), "{accepted}");
        }
        for refused in ["gzip;q=0", "gzip;q=0.0, br", "br, deflate", "", "xgzip"] {
            assert!(!accepts_gzip(Some(refused)), "{refused}");
        }
        assert!(!accepts_gzip(None));
    }

    #[tokio::test]
    async fn large_bodies_are_gzipped() {
        let out = encode_body(big(), Some("gzip")).await;
        assert_eq!(out.encoding, Some("gzip"));
        assert!(out.body.len() < big().len());
        let mut plain = Vec::new();
        GzDecoder::new(&out.body[..])
            .read_to_end(&mut plain)
            .unwrap();
        assert_eq!(plain, big());
    }

    #[tokio::test]
    async fn small_and_unaccepted_bodies_are_left_alone() {
        for (body, accepted) in [
            (Bytes::from("{}"), Some("gzip")),
            (big(), Some("br")),
            (big(), None),
        ] {
            let out = encode_body(body.clone(), accepted).await;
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
