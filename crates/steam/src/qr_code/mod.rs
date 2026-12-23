//! The sign-in QR code as an SVG, byte for byte what the npm `qrcode` package draws.
//!
//! Follows npm `qrcode` by Ryan Day and contributors, MIT. See `CREDITS.md`.

mod config;
mod mask;
mod segment;

use std::fmt::Write;

use qrcodegen::{DataTooLong, Mask, QrCode, QrSegment, Version};

use config::{DARK, ERROR_CORRECTION, LIGHT, MARGIN};
use segment::{optimised_segments, raw_segments};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("The text is too long for a QR code")]
pub struct TextTooLong;

impl From<DataTooLong> for TextTooLong {
    fn from(_: DataTooLong) -> Self {
        Self
    }
}

/// Draws `text` as an SVG document with a one-module margin.
pub fn svg(text: &str) -> Result<String, TextTooLong> {
    Ok(render(&encode(text)?))
}

fn encode_with(segments: &[QrSegment], mask: u8) -> Result<QrCode, DataTooLong> {
    QrCode::encode_segments_advanced(
        segments,
        ERROR_CORRECTION,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(mask)),
        false,
    )
}

fn encode(text: &str) -> Result<QrCode, TextTooLong> {
    // The best split depends on the version, and the version on the split. npm guesses the
    // version from the naive split, and so must we to end up with the same bits.
    let version = encode_with(&raw_segments(text), 0).map_or(Version::MAX, |code| code.version());
    let segments = optimised_segments(text, version);
    let mut best = encode_with(&segments, 0)?;
    let mut lowest = mask::penalty(&best);
    for mask in 1..8 {
        let code = encode_with(&segments, mask)?;
        let penalty = mask::penalty(&code);
        if penalty < lowest {
            (best, lowest) = (code, penalty);
        }
    }
    Ok(best)
}

fn render(code: &QrCode) -> String {
    let size = code.size();
    let full = size + MARGIN * 2;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {full} {full}\" \
         shape-rendering=\"crispEdges\"><path fill=\"{LIGHT}\" d=\"M0 0h{full}v{full}H0z\"/>\
         <path stroke=\"{DARK}\" d=\"{}\"/></svg>\n",
        path(code)
    )
}

/// One horizontal stroke per run of dark modules.
fn path(code: &QrCode) -> String {
    let mut path = String::new();
    // Writing to a String cannot fail.
    for row in 0..code.size() {
        let mut row_started = false;
        let mut gap = 0;
        let mut col = 0;
        while col < code.size() {
            if !code.get_module(col, row) {
                gap += 1;
                col += 1;
                continue;
            }
            let _ = if row_started {
                write!(path, "m{gap} 0")
            } else {
                // Strokes are centred on the row, hence the half.
                write!(path, "M{} {}.5", col + MARGIN, row + MARGIN)
            };
            let start = col;
            while code.get_module(col, row) {
                col += 1;
            }
            let _ = write!(path, "h{}", col - start);
            row_started = true;
            gap = 0;
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use sha1::{Digest, Sha1};

    use super::*;
    use crate::testing::{from_hex, golden};

    #[derive(Deserialize)]
    struct Sample {
        text: String,
        rows: Vec<String>,
        svg: String,
    }

    fn samples() -> Vec<Sample> {
        golden(include_str!("../../../../fixtures/golden/steam/qr.json"))
    }

    #[test]
    fn modules_match_npm_qrcode() {
        for sample in samples() {
            let code = encode(&sample.text).unwrap();
            let rows: Vec<String> = (0..code.size())
                .map(|row| {
                    let bit = |col| if code.get_module(col, row) { '1' } else { '0' };
                    (0..code.size()).map(bit).collect()
                })
                .collect();
            assert_eq!(rows, sample.rows, "{}", sample.text);
        }
    }

    #[test]
    fn svg_matches_npm_qrcode() {
        for sample in samples() {
            assert_eq!(svg(&sample.text).unwrap(), sample.svg, "{}", sample.text);
        }
    }

    #[derive(Deserialize)]
    struct Hashed {
        text: String,
        sha1: String,
    }

    #[test]
    fn svg_hashes_match_npm_qrcode_for_many_texts() {
        let samples: Vec<Hashed> = golden(include_str!(
            "../../../../fixtures/golden/steam/qr-hashes.json"
        ));
        let wrong: Vec<_> = samples
            .iter()
            .filter(|sample| Sha1::digest(svg(&sample.text).unwrap())[..] != from_hex(&sample.sha1))
            .map(|sample| &sample.text)
            .collect();
        assert!(!samples.is_empty() && wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn refuses_text_that_cannot_fit() {
        assert_eq!(svg(&"x".repeat(5000)), Err(TextTooLong));
    }
}
