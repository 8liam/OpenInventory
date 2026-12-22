//! The content security policy of the web app's pages.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use scraper::{Html, Selector};
use sha2::{Digest, Sha256};

/// Styles may be inline because components set them as attributes. Item images and highlight
/// videos come from whichever hosts the public item data names.
const FIXED: &str = "default-src 'self'; style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: https:; media-src 'self' https:; object-src 'none'; base-uri 'none'; \
    form-action 'self'; frame-ancestors 'none'; script-src 'self' 'wasm-unsafe-eval'";
const INLINE_SCRIPTS: &str = "script:not([src])";

/// The policy for this page. It runs WebAssembly, scripts from this server, and the inline
/// scripts the build put in the page, each allowed by its hash. No other inline script runs.
pub(super) fn policy_for(html: &[u8]) -> String {
    let mut policy = FIXED.to_owned();
    let Ok(inline_scripts) = Selector::parse(INLINE_SCRIPTS) else {
        return policy;
    };
    // The parser reads line ends the way a browser does before it hashes the text.
    let page = Html::parse_document(&String::from_utf8_lossy(html));
    for script in page.select(&inline_scripts) {
        let text: String = script.text().collect();
        let hash = BASE64_STANDARD.encode(Sha256::digest(text));
        policy.push_str(" 'sha256-");
        policy.push_str(&hash);
        policy.push('\'');
    }
    policy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn script_sources(html: &str) -> String {
        let policy = policy_for(html.as_bytes());
        let (_, sources) = policy.split_once("script-src ").unwrap();
        sources.to_owned()
    }

    #[test]
    fn each_inline_script_is_allowed_by_its_hash_and_nothing_else_is() {
        // The hash is the one from the CSP specification's own example.
        assert_eq!(
            script_sources("<script>alert('Hello, world.');</script><script src='/a.js'></script>"),
            "'self' 'wasm-unsafe-eval' 'sha256-qznLcsROx4GACP2dm0UCKCzCG+HiZ1guq6ZZDob/Tng='"
        );
        assert_eq!(
            script_sources("<p onclick='x()'></p>"),
            "'self' 'wasm-unsafe-eval'"
        );
    }

    #[test]
    fn windows_line_ends_hash_as_a_browser_reads_them() {
        assert_eq!(
            script_sources("<script>a\r\nb</script>"),
            script_sources("<script>a\nb</script>")
        );
    }

    #[test]
    fn the_pages_own_scripts_are_covered() {
        let page = include_str!("../../../web/index.html");
        assert_eq!(script_sources(page).matches("'sha256-").count(), 1);
    }
}
